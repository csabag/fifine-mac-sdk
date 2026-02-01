#!/bin/bash
# Packet Tracer - Monitor USB HID traffic without exclusive access
# Uses DTrace to monitor at the kernel level

echo "🔍 Fifine D6 Packet Tracer"
echo "=========================="
echo ""
echo "This script monitors USB HID traffic without requiring exclusive device access."
echo "It works by tracing at the kernel/IOKit level."
echo ""
echo "⚠️  Requires sudo access"
echo ""

VID="0x3142"
PID="0x0007"

# Check if running as root
if [ "$EUID" -ne 0 ]; then 
    echo "Please run with sudo:"
    echo "  sudo $0"
    exit 1
fi

echo "📡 Starting packet trace for Fifine D6 (VID: $VID, PID: $PID)"
echo "Press Ctrl+C to stop"
echo ""
echo "────────────────────────────────────────────────────────────"
echo ""

# Create a DTrace script to monitor IOKit HID operations
cat << 'EOF' > /tmp/fifine-trace.d
#!/usr/sbin/dtrace -s

#pragma D option quiet
#pragma D option switchrate=10hz

dtrace:::BEGIN
{
    printf("Monitoring IOKit HID operations...\n\n");
}

/* Monitor IOHIDDevice operations */
fbt::IOHIDDevice::*:entry
/execname != "dtrace"/
{
    printf("[%Y] %s -> %s\n", walltimestamp, execname, probefunc);
}

/* Monitor data transfers */
fbt::IOHIDDevice::handleReport:entry
/execname != "dtrace"/
{
    this->report = (uint8_t *)arg1;
    this->length = arg2;
    printf("[%Y] REPORT from %s (length: %d)\n", walltimestamp, execname, this->length);
    
    /* Print first 32 bytes in hex */
    printf("  Data: ");
    this->i = 0;
    while (this->i < this->length && this->i < 32) {
        printf("%02x ", this->report[this->i]);
        this->i++;
    }
    printf("\n");
}

/* Monitor write operations */
fbt::IOHIDDevice::setReport:entry
/execname != "dtrace"/
{
    this->report = (uint8_t *)arg2;
    this->length = arg3;
    printf("[%Y] WRITE from %s (length: %d)\n", walltimestamp, execname, this->length);
    
    printf("  Data: ");
    this->i = 0;
    while (this->i < this->length && this->i < 32) {
        printf("%02x ", this->report[this->i]);
        this->i++;
    }
    printf("\n");
}
EOF

chmod +x /tmp/fifine-trace.d

echo "Starting DTrace (this may take a moment)..."
echo ""

# Run DTrace
/tmp/fifine-trace.d 2>&1 | tee "fifine-trace-$(date +%Y%m%d-%H%M%S).log"
