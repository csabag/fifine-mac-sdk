#![cfg(target_family = "unix")]

use hidapi::{HidApi, HidDevice};
use image::{imageops, DynamicImage, ImageBuffer, ImageFormat, Rgba};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use thiserror::Error;

const FIFINE_VID: u16 = 0x3142;
const FIFINE_PID: u16 = 0x0007;
const USAGE_PAGE: u16 = 0xffa0;

const SOCKET_DEFAULT: &str = "/tmp/fifine-d6.sock";

const INIT_SEQUENCE: &[(&str, &[u8])] = &[
    (
        "DIS",
        &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00],
    ),
    (
        "LIG",
        &[
            0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00,
        ],
    ),
    (
        "QUCMD",
        &[
            0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44, 0x11, 0x11, 0x00,
            0x11, 0x00, 0x11,
        ],
    ),
    (
        "LIG",
        &[
            0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00, 0x2a, 0x00,
        ],
    ),
    (
        "CLE",
        &[
            0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00, 0x00, 0xff,
        ],
    ),
];

const STP_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x53, 0x54, 0x50, 0x00, 0x00];
const HAN_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x48, 0x41, 0x4e, 0x00, 0x00];
const DIS_COMMAND: &[u8] = &[0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00];

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMessage {
    Init,
    SetButtonImage {
        button: u8,
        #[serde(with = "serde_bytes")]
        data: ByteBuf,
    },
    SubscribeEvents,
    Shutdown,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMessage {
    Ok,
    Error { message: String },
    Event { button: u8, state: ButtonState },
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum ButtonState {
    Down,
    Up,
}

#[derive(Debug, Clone)]
struct ButtonEvent {
    button: u8,
    state: ButtonState,
}

#[derive(Debug)]
enum DeviceCommand {
    Init {
        resp: ResponseSender,
    },
    SetButtonImage {
        button: u8,
        data: Vec<u8>,
        resp: ResponseSender,
    },
    RegisterSubscriber {
        tx: mpsc::Sender<ButtonEvent>,
        resp: ResponseSender,
    },
    Shutdown {
        resp: ResponseSender,
    },
}

type CommandSender = mpsc::Sender<DeviceCommand>;
type ResponseSender = mpsc::Sender<Result<(), DeviceError>>;

#[derive(Debug, Error)]
enum DeviceError {
    #[error("hid error: {0}")]
    Hid(String),
    #[error("device not found")]
    DeviceNotFound,
    #[error("manager not running")]
    ManagerStopped,
}

impl From<hidapi::HidError> for DeviceError {
    fn from(value: hidapi::HidError) -> Self {
        DeviceError::Hid(value.to_string())
    }
}

struct DeviceManager {
    api: HidApi,
    cmd_rx: mpsc::Receiver<DeviceCommand>,
    subscribers: Vec<mpsc::Sender<ButtonEvent>>,
    initialized: bool,
}

impl DeviceManager {
    fn new(api: HidApi, cmd_rx: mpsc::Receiver<DeviceCommand>) -> Self {
        DeviceManager {
            api,
            cmd_rx,
            subscribers: Vec::new(),
            initialized: false,
        }
    }

    fn run(mut self) {
        loop {
            match self.cmd_rx.recv_timeout(Duration::from_millis(30)) {
                Ok(cmd) => {
                    if !self.handle_command(cmd) {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }

            if let Err(err) = self.poll_events() {
                eprintln!("⚠️  Event polling error: {err}");
            }
        }
    }

    fn handle_command(&mut self, cmd: DeviceCommand) -> bool {
        match cmd {
            DeviceCommand::Init { resp } => {
                let result = self.run_init();
                let _ = resp.send(result);
            }
            DeviceCommand::SetButtonImage { button, data, resp } => {
                let result = self.send_button_image(button, &data);
                let _ = resp.send(result);
            }
            DeviceCommand::RegisterSubscriber { tx, resp } => {
                self.subscribers.push(tx);
                let _ = resp.send(Ok(()));
            }
            DeviceCommand::Shutdown { resp } => {
                let _ = resp.send(Ok(()));
                return false;
            }
        }
        true
    }

    fn run_init(&mut self) -> Result<(), DeviceError> {
        let device = self.open_usage(0x0001)?;
        for (name, payload) in INIT_SEQUENCE {
            write_padded(&device, payload)?;
            println!("   ↳ {name} command sent");
            thread::sleep(Duration::from_millis(10));
        }
        self.initialized = true;
        Ok(())
    }

fn send_button_image(&mut self, button: u8, data: &[u8]) -> Result<(), DeviceError> {
        self.ensure_initialized()?;
        let device = self.open_usage(0x0001)?;
        let len = data.len() as u16;
        let mut header = [0u8; 13];
        header[..10].copy_from_slice(b"CRT\0\0BAT\0\0");
        header[10] = (len >> 8) as u8;
        header[11] = (len & 0xff) as u8;
        header[12] = button;
        write_padded(&device, &header)?;
        thread::sleep(Duration::from_millis(2));

        for chunk in data.chunks(512) {
            let mut packet = [0u8; 512];
            packet[..chunk.len()].copy_from_slice(chunk);
            device.write(&packet).map_err(DeviceError::from)?;
            thread::sleep(Duration::from_millis(2));
        }
        write_padded(&device, STP_COMMAND)?;
        thread::sleep(Duration::from_millis(10));
        write_padded(&device, HAN_COMMAND)?;
        write_padded(&device, DIS_COMMAND)?;

        Ok(())
    }

    fn poll_events(&mut self) -> Result<(), DeviceError> {
        if !self.initialized {
            return Ok(());
        }

        if self.subscribers.is_empty() {
            return Ok(());
        }

        let device = self.open_usage(0x0002)?;
        let mut buf = [0u8; 512];
        match device.read_timeout(&mut buf, 25) {
            Ok(n) if n >= 11 && &buf[0..7] == b"ACK\0\0OK" => {
                let button = buf[9];
                let state = if buf[10] == 0x01 {
                    ButtonState::Down
                } else {
                    ButtonState::Up
                };
                self.broadcast_event(ButtonEvent { button, state });
            }
            Ok(_) => {}
            Err(e) => return Err(DeviceError::from(e)),
        }
        Ok(())
    }

    fn ensure_initialized(&mut self) -> Result<(), DeviceError> {
        if !self.initialized {
            self.run_init()?;
        }
        Ok(())
    }

    fn broadcast_event(&mut self, event: ButtonEvent) {
        self.subscribers
            .retain(|tx| tx.send(event.clone()).is_ok());
    }

    fn open_usage(&self, usage: u16) -> Result<HidDevice, DeviceError> {
        self
            .api
            .device_list()
            .find(|dev| {
                dev.vendor_id() == FIFINE_VID
                    && dev.product_id() == FIFINE_PID
                    && dev.usage_page() == USAGE_PAGE
                    && dev.usage() == usage
            })
            .ok_or(DeviceError::DeviceNotFound)?
            .open_device(&self.api)
            .map_err(DeviceError::from)
    }
}

fn write_padded(device: &HidDevice, payload: &[u8]) -> Result<(), DeviceError> {
    if payload.len() > 512 {
        return Err(DeviceError::Hid("payload too large".into()));
    }
    let mut packet = [0u8; 512];
    packet[..payload.len()].copy_from_slice(payload);
    device.write(&packet).map_err(DeviceError::from)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let socket_path = env::var("FIFINE_D6_SOCKET").unwrap_or_else(|_| SOCKET_DEFAULT.to_string());
    if let Some(dir) = Path::new(&socket_path).parent() {
        fs::create_dir_all(dir)?;
    }
    if Path::new(&socket_path).exists() {
        fs::remove_file(&socket_path)?;
    }

    let listener = UnixListener::bind(&socket_path)?;
    listener.set_nonblocking(true)?;
    println!("🛰️  Fifine D6 daemon listening on {socket_path}");

    let (cmd_tx, cmd_rx) = mpsc::channel();
    let running = Arc::new(AtomicBool::new(true));
    let running_accept = running.clone();
    let manager_thread = {
        let api = HidApi::new()?;
        thread::spawn(move || {
            let manager = DeviceManager::new(api, cmd_rx);
            manager.run();
        })
    };
    start_counter_button(cmd_tx.clone());

    while running_accept.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _addr)) => {
                let tx = cmd_tx.clone();
                let run_flag = running_accept.clone();
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, tx, run_flag) {
                        eprintln!("⚠️  Client handler error: {e}");
                    }
                });
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                eprintln!("⚠️  Listener error: {e}");
                break;
            }
        }
    }

    running.store(false, Ordering::SeqCst);
    drop(cmd_tx);
    let _ = manager_thread.join();
    fs::remove_file(socket_path).ok();
    Ok(())
}

fn handle_client(
    stream: UnixStream,
    cmd_tx: CommandSender,
    running: Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
    let reader = stream.try_clone()?;
    let mut reader = BufReader::new(reader);
    let mut writer = stream;
    let mut line = String::new();

    loop {
        line.clear();
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }
        let msg: ClientMessage = match serde_json::from_str(line.trim()) {
            Ok(m) => m,
            Err(e) => {
                send_response(&mut writer, &ServerMessage::Error { message: format!("invalid json: {e}") })?;
                continue;
            }
        };

        match msg {
            ClientMessage::Init => {
                let status =
                    execute_command(&cmd_tx, |resp| DeviceCommand::Init { resp })?;
                respond(&mut writer, status)?;
            }
            ClientMessage::SetButtonImage { button, data } => {
                let payload = data.into_vec();
                let status = execute_command(&cmd_tx, move |resp| DeviceCommand::SetButtonImage {
                    button,
                    data: payload,
                    resp,
                })?;
                respond(&mut writer, status)?;
            }
            ClientMessage::SubscribeEvents => {
                let (status, event_rx) = register_subscriber(&cmd_tx)?;
                let success = status.is_ok();
                respond(&mut writer, status)?;
                if success {
                    if let Some(rx) = event_rx {
                        stream_events(rx, writer)?;
                    }
                }
                break;
            }
            ClientMessage::Shutdown => {
                let status =
                    execute_command(&cmd_tx, |resp| DeviceCommand::Shutdown { resp })?;
                respond(&mut writer, status)?;
                running.store(false, Ordering::SeqCst);
                break;
            }
        }
    }
    Ok(())
}

fn respond(
    writer: &mut UnixStream,
    status: Result<(), DeviceError>,
) -> Result<(), Box<dyn std::error::Error>> {
    let msg = match status {
        Ok(()) => ServerMessage::Ok,
        Err(e) => ServerMessage::Error {
            message: e.to_string(),
        },
    };
    send_response(writer, &msg)
}

fn send_response(
    writer: &mut UnixStream,
    msg: &ServerMessage,
) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string(msg)?;
    writer.write_all(json.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    Ok(())
}

fn stream_events(
    rx: mpsc::Receiver<ButtonEvent>,
    mut writer: UnixStream,
) -> Result<(), Box<dyn std::error::Error>> {
    for event in rx {
        let msg = ServerMessage::Event {
            button: event.button,
            state: event.state,
        };
        if let Err(e) = send_response(&mut writer, &msg) {
            return Err(e);
        }
    }
    Ok(())
}

fn start_counter_button(cmd_tx: CommandSender) {
    let tx = cmd_tx.clone();
    thread::spawn(move || {
        if let Err(e) = counter_task(tx) {
            eprintln!("⚠️  Counter task exited: {e}");
        }
    });
}

fn counter_task(cmd_tx: CommandSender) -> Result<(), String> {
    auto_init(&cmd_tx).map_err(|e| e.to_string())?;

    let mut counter: u32 = 0;
    push_counter_frame(&cmd_tx, counter).map_err(|e| e.to_string())?;

    loop {
        let (status, event_rx_opt) =
            register_subscriber(&cmd_tx).map_err(|e| format!("subscribe error: {e}"))?;
        if let Err(e) = status {
            thread::sleep(Duration::from_millis(200));
            eprintln!("⚠️  Counter subscriber rejected: {e}");
            continue;
        }
        let event_rx = match event_rx_opt {
            Some(rx) => rx,
            None => {
                thread::sleep(Duration::from_millis(200));
                continue;
            }
        };

        for event in event_rx {
            if event.button == 15 && matches!(event.state, ButtonState::Down) {
                counter = counter.wrapping_add(1);
                println!("🔢 Button 15 counter -> {}", counter);
                if let Err(e) = push_counter_frame(&cmd_tx, counter) {
                    eprintln!("⚠️  Counter update failed: {e}");
                }
            }
        }

        thread::sleep(Duration::from_millis(200));
    }
}

fn register_subscriber(
    cmd_tx: &CommandSender,
) -> Result<(Result<(), DeviceError>, Option<mpsc::Receiver<ButtonEvent>>), Box<dyn std::error::Error>>
{
    let (resp_tx, resp_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();
    cmd_tx.send(DeviceCommand::RegisterSubscriber {
        tx: event_tx,
        resp: resp_tx,
    })?;
    let status = resp_rx.recv().unwrap_or(Err(DeviceError::ManagerStopped));
    let receiver = if status.is_ok() { Some(event_rx) } else { None };
    Ok((status, receiver))
}

fn auto_init(cmd_tx: &CommandSender) -> Result<(), Box<dyn std::error::Error>> {
    match execute_command(cmd_tx, |resp| DeviceCommand::Init { resp })? {
        Ok(()) => {
            println!("✅ Daemon auto-init completed");
            Ok(())
        }
        Err(e) => Err(format!("init failed: {e}").into()),
    }
}

fn push_counter_frame(
    cmd_tx: &CommandSender,
    value: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let frame = generate_counter_image(value);
    match execute_command(cmd_tx, move |resp| DeviceCommand::SetButtonImage {
        button: 15,
        data: frame,
        resp,
    })? {
        Ok(()) => Ok(()),
        Err(e) => Err(format!("send frame failed: {e}").into()),
    }
}

fn generate_counter_image(value: u32) -> Vec<u8> {
    const PALETTE: &[[u8; 3]] = &[
        [220, 50, 50],
        [50, 220, 50],
        [50, 120, 255],
        [245, 200, 60],
        [200, 80, 200],
        [70, 200, 200],
    ];

    let color = PALETTE[(value as usize) % PALETTE.len()];
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_pixel(BUTTON_SIZE, BUTTON_SIZE, Rgba([color[0], color[1], color[2], 255]));
    let text = format!("{:04}", value % 10_000);
    draw_text(&mut img, &text);

    let rotated = imageops::rotate180(&img);
    let rgb = DynamicImage::ImageRgba8(rotated).into_rgb8();
    let mut out = Vec::new();
    {
        let mut cursor = Cursor::new(&mut out);
        rgb.write_to(&mut cursor, ImageFormat::Jpeg).expect("write jpeg");
    }
    out
}

fn draw_text(img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, text: &str) {
    const GLYPH_WIDTH: i32 = 5;
    const GLYPH_HEIGHT: i32 = 7;
    const SPACING: i32 = 1;

    let len = text.chars().count() as i32;
    if len == 0 {
        return;
    }

    let mut scale = (BUTTON_SIZE as i32) / (len * (GLYPH_WIDTH + SPACING)).max(1);
    scale = scale.max(1);
    let max_scale_height = (BUTTON_SIZE as i32) / GLYPH_HEIGHT;
    if max_scale_height > 0 {
        scale = scale.min(max_scale_height);
    }

    let total_width = len * (GLYPH_WIDTH + SPACING) * scale - SPACING * scale;
    let start_x = ((BUTTON_SIZE as i32 - total_width) / 2).max(0);
    let start_y = ((BUTTON_SIZE as i32 - GLYPH_HEIGHT * scale) / 2).max(0);

    for (i, ch) in text.chars().enumerate() {
        if let Some(pattern) = DIGIT_GLYPHS
            .iter()
            .find(|(glyph, _)| *glyph == ch)
            .map(|(_, pattern)| pattern)
        {
            let ox = start_x + i as i32 * (GLYPH_WIDTH + SPACING) * scale;
            draw_pattern(img, pattern, ox, start_y, scale);
        }
    }
}

fn draw_pattern(
    img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    pattern: &[&str; 7],
    ox: i32,
    oy: i32,
    scale: i32,
) {
    for (row, line) in pattern.iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '1' {
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = ox + col as i32 * scale + dx;
                        let y = oy + row as i32 * scale + dy;
                        if x >= 0 && y >= 0 && x < BUTTON_SIZE as i32 && y < BUTTON_SIZE as i32 {
                            img.put_pixel(x as u32, y as u32, Rgba([255, 255, 255, 255]));
                        }
                    }
                }
            }
        }
    }
}

const DIGIT_GLYPHS: &[(char, [&str; 7])] = &[
    (
        '0',
        [
            "11111",
            "10001",
            "10001",
            "10001",
            "10001",
            "10001",
            "11111",
        ],
    ),
    (
        '1',
        [
            "00100",
            "01100",
            "00100",
            "00100",
            "00100",
            "00100",
            "01110",
        ],
    ),
    (
        '2',
        [
            "11111",
            "00001",
            "00001",
            "11111",
            "10000",
            "10000",
            "11111",
        ],
    ),
    (
        '3',
        [
            "11111",
            "00001",
            "00001",
            "01111",
            "00001",
            "00001",
            "11111",
        ],
    ),
    (
        '4',
        [
            "10001",
            "10001",
            "10001",
            "11111",
            "00001",
            "00001",
            "00001",
        ],
    ),
    (
        '5',
        [
            "11111",
            "10000",
            "10000",
            "11111",
            "00001",
            "00001",
            "11111",
        ],
    ),
    (
        '6',
        [
            "11111",
            "10000",
            "10000",
            "11111",
            "10001",
            "10001",
            "11111",
        ],
    ),
    (
        '7',
        [
            "11111",
            "00001",
            "00010",
            "00100",
            "01000",
            "01000",
            "01000",
        ],
    ),
    (
        '8',
        [
            "11111",
            "10001",
            "10001",
            "11111",
            "10001",
            "10001",
            "11111",
        ],
    ),
    (
        '9',
        [
            "11111",
            "10001",
            "10001",
            "11111",
            "00001",
            "00001",
            "11111",
        ],
    ),
];

fn execute_command<F>(
    cmd_tx: &CommandSender,
    builder: F,
) -> Result<Result<(), DeviceError>, Box<dyn std::error::Error>>
where
    F: FnOnce(ResponseSender) -> DeviceCommand,
{
    let (resp_tx, resp_rx) = mpsc::channel();
    let command = builder(resp_tx);
    cmd_tx.send(command)?;
    Ok(resp_rx.recv().unwrap_or(Err(DeviceError::ManagerStopped)))
}
const BUTTON_SIZE: u32 = 100;
