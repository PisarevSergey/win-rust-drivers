use win::{
    _MODE_KernelMode as KernelMode, AutoDeleteDevice, DRIVER_OBJECT, IO_NO_INCREMENT, IRP,
    IRP_MJ_CLEANUP, IRP_MJ_CLOSE, IRP_MJ_CREATE, IRP_MJ_DEVICE_CONTROL, IofCompleteRequest,
    NTSTATUS, PDEVICE_OBJECT, PIRP, STATUS_SUCCESS, ULONG_PTR, UNICODE_STRING,
    get_current_stack_location, get_irp_status, kd_print_ln,
};

use sysmon_common::{IOCTL_CENTRAL_PROCESS_START_STOP_NOTIFY, ProcessEventType};

use crate::control_device::{SymLink, try_create_device};
use crate::events::{ProcessExitEvent, ProcessStartEvent, SystemEvent, SystemEvents};

use core::option::Option;
use core::result::Result;

static mut DRIVER: Driver = Driver::new();

pub fn get_driver() -> &'static mut Driver {
    unsafe { &mut *&raw mut DRIVER }
}

pub fn destroy_driver() {
    unsafe { core::ptr::drop_in_place(&raw mut DRIVER) };
}

pub struct Driver {
    #[allow(dead_code)]
    symlink: Option<SymLink>,
    #[allow(dead_code)]
    cdo: Option<AutoDeleteDevice>,
    events: Option<SystemEvents>,
}

impl Driver {
    pub const fn new() -> Self {
        Self {
            cdo: None,
            symlink: None,
            events: None,
        }
    }

    pub fn init(&mut self, driver: &mut DRIVER_OBJECT) -> Result<(), NTSTATUS> {
        let cdo = try_create_device(driver)?;
        let symlink = SymLink::try_create()?;

        driver.MajorFunction[IRP_MJ_CREATE as usize] = Some(on_create);
        driver.MajorFunction[IRP_MJ_CLEANUP as usize] = Some(on_cleanup);
        driver.MajorFunction[IRP_MJ_CLOSE as usize] = Some(on_close);
        driver.MajorFunction[IRP_MJ_DEVICE_CONTROL as usize] = Some(on_ioctl);

        kd_print_ln!("driver create success");
        self.cdo = Some(cdo);
        self.symlink = Some(symlink);
        self.events = Some(SystemEvents::default());

        Ok(())
    }
}

unsafe extern "C" fn on_ioctl(_device_object: PDEVICE_OBJECT, irp: PIRP) -> NTSTATUS {
    let irp = unsafe { &mut *irp };

    let current_sl = get_current_stack_location(irp);
    let code = unsafe { current_sl.Parameters.DeviceIoControl.IoControlCode };

    kd_print_ln!("central: ioctl 0x%x for device %p", code, _device_object);

    match code {
        IOCTL_CENTRAL_PROCESS_START_STOP_NOTIFY => dispatch_process_event(irp),
        _ => {
            kd_print_ln!("unexpected ioctl 0x%x", code);
        }
    };

    complete_irp_success(irp)
}

unsafe extern "C" fn on_create(_device_object: PDEVICE_OBJECT, irp: PIRP) -> NTSTATUS {
    kd_print_ln!("central: create for device %p", _device_object);

    let irp = unsafe { &mut *irp };
    complete_irp_success(irp)
}

unsafe extern "C" fn on_cleanup(_device_object: PDEVICE_OBJECT, irp: PIRP) -> NTSTATUS {
    kd_print_ln!("central: cleanup for device %p", _device_object);

    let irp = unsafe { &mut *irp };
    complete_irp_success(irp)
}

unsafe extern "C" fn on_close(_device_object: PDEVICE_OBJECT, irp: PIRP) -> NTSTATUS {
    kd_print_ln!("central: close for device %p", _device_object);

    let irp = unsafe { &mut *irp };
    complete_irp_success(irp)
}

fn complete_irp_success(irp: &mut IRP) -> NTSTATUS {
    complete_irp_with_params(irp, STATUS_SUCCESS, 0)
}

fn complete_irp_with_params(irp: &mut IRP, status: NTSTATUS, info: ULONG_PTR) -> NTSTATUS {
    *get_irp_status(irp) = status;
    irp.IoStatus.Information = info;

    unsafe { IofCompleteRequest(irp, IO_NO_INCREMENT as i8) };

    status
}

fn dispatch_process_event(irp: &IRP) {
    if irp.RequestorMode != KernelMode as i8 {
        kd_print_ln!("central: IOCTL_CENTRAL_PROCESS_START_STOP_NOTIFY from user mode, ignore");
        return;
    }

    let Some(ref mut events) = get_driver().events else {
        kd_print_ln!("no system events collection exists");
        return;
    };

    let process_event = unsafe { irp.AssociatedIrp.SystemBuffer };
    let process_event = process_event as *const sysmon_common::ProcessNotify;
    let process_event = unsafe { &*process_event };

    let ProcessEventType::Start(start_info) = process_event.event else {
        kd_print_ln!("central: process exit: pid - 0x%llx", process_event.pid);

        let proc_exit = ProcessExitEvent {
            pid: process_event.pid,
        };
        let proc_exit = SystemEvent::ProcessExit(proc_exit);

        match events.try_push_back(proc_exit) {
            Ok(_) => {}
            Err(_) => {
                kd_print_ln!(
                    "central: failed to insert process exxit event to event queue; event lost"
                );
            }
        }
        return;
    };

    let image_path = if let Some(image_path) = start_info.image_path {
        win::to_unicode_string(image_path)
    } else {
        UNICODE_STRING::default()
    };
    let command_line = if let Some(command_line) = start_info.command_line {
        win::to_unicode_string(command_line)
    } else {
        UNICODE_STRING::default()
    };

    kd_print_ln!(
        "central: process start: pid - %p; ppid - %p; image path - %wZ; command_line - %wZ",
        process_event.pid,
        start_info.ppid,
        &raw const image_path,
        &raw const command_line
    );

    let proc_start = ProcessStartEvent {
        pid: process_event.pid,
    };
    let proc_start = SystemEvent::ProcessStart(proc_start);
    if let Err(_) = events.try_push_back(proc_start) {
        kd_print_ln!("central: failed to insert process start event to event queue; event lost");
    };
}
