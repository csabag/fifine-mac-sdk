#!/bin/bash
echo "📡 USB/HID Traffic Capture"
echo "=========================="
echo ""
echo "This will capture system calls while Fifine app runs."
echo ""
echo "Steps:"
echo "1. This script will start monitoring"
echo "2. Start the Fifine Control Deck app"
echo "3. Press a few buttons"
echo "4. Press Ctrl+C to stop monitoring"
echo "5. Check fifine-traffic.log for captured data"
echo ""
read -p "Press ENTER to start monitoring..."

sudo dtrace -n '
syscall::write*:entry,
syscall::read*:entry
/execname == "fifine Control Deck"/
{
    printf("%s: fd=%d, size=%d\n", probefunc, arg0, arg2);
}

syscall::ioctl:entry
/execname == "fifine Control Deck"/
{
    printf("ioctl: fd=%d, request=0x%x\n", arg0, arg1);
}
' 2>&1 | tee fifine-traffic.log
