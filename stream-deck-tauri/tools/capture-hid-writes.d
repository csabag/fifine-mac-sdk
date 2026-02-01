#!/usr/sbin/dtrace -s

/*
 * Capture IOHIDDeviceSetReport calls from FIFINE Control Deck app
 * This shows us exactly what the app sends to the device during initialization
 */

#pragma D option quiet
#pragma D option switchrate=10hz

dtrace:::BEGIN
{
    printf("╔══════════════════════════════════════════════════════╗\n");
    printf("║  FIFINE Initialization Capture (dtrace)             ║\n");
    printf("╚══════════════════════════════════════════════════════╝\n\n");
    printf("Waiting for FIFINE Control Deck app to start...\n\n");
}

/* 
 * Hook IOHIDDeviceSetReport - this is how apps write data to HID devices
 * Args: device, reportType, reportID, report (data), reportLength
 */
pid$target::IOHIDDeviceSetReport:entry
{
    this->report_type = arg1;
    this->report_id = arg2;
    this->data_ptr = arg3;
    this->data_len = arg4;
    
    printf("════════════════════════════════════════════════════\n");
    printf("⏰ Time: %Y\n", walltimestamp);
    printf("📤 IOHIDDeviceSetReport called\n");
    printf("   Report Type: %d\n", this->report_type);
    printf("   Report ID: 0x%02x\n", this->report_id);
    printf("   Data Length: %d bytes\n", this->data_len);
    printf("   Data (hex): ");
    
    /* Print first 64 bytes of data */
    tracemem(copyin(this->data_ptr, this->data_len > 64 ? 64 : this->data_len), 
             this->data_len > 64 ? 64 : this->data_len);
    printf("\n");
}

/*
 * Hook IOHIDDeviceGetReport - this is how apps read from HID devices
 */
pid$target::IOHIDDeviceGetReport:entry
{
    this->report_type = arg1;
    this->report_id = arg2;
    
    printf("════════════════════════════════════════════════════\n");
    printf("⏰ Time: %Y\n", walltimestamp);
    printf("📥 IOHIDDeviceGetReport called\n");
    printf("   Report Type: %d\n", this->report_type);
    printf("   Report ID: 0x%02x\n", this->report_id);
    printf("\n");
}

pid$target::IOHIDDeviceGetReport:return
/arg1 != 0/
{
    printf("   ↳ Returned data (hex): ");
    tracemem(copyin(arg3, arg4 > 64 ? 64 : arg4), arg4 > 64 ? 64 : arg4);
    printf("\n\n");
}

dtrace:::END
{
    printf("\n╔══════════════════════════════════════════════════════╗\n");
    printf("║  Capture Complete                                    ║\n");
    printf("╚══════════════════════════════════════════════════════╝\n");
}
