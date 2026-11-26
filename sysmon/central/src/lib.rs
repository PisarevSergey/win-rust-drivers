#![no_std]

extern crate alloc;

mod control_device;
mod driver;
mod events;

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
use core::panic::PanicInfo;

use win::{
    _POOL_TYPE_NonPagedPoolNx as NonPagedPoolNx, DbgPrint, NTSTATUS, PCSTR, PDRIVER_OBJECT,
    PUNICODE_STRING, STATUS_SUCCESS, ULONG_PTR, kd_print_ln,
};

const POOL_TAG: u32 = u32::from_be_bytes(*b"Cent");

static mut DRIVER: driver::Driver = driver::Driver::new();

#[unsafe(no_mangle)]
extern "system" fn DriverEntry(driver: PDRIVER_OBJECT, reg_path: PUNICODE_STRING) -> NTSTATUS {
    kd_print_ln!("DriverEntry: driver - %p; reg path: %wZ", driver, reg_path);

    let driver = unsafe { &mut *driver };
    driver.DriverUnload = Some(unload);

    match driver::Driver::try_create(driver) {
        Ok(drv) => unsafe { DRIVER = drv },
        Err(status) => return status,
    }

    STATUS_SUCCESS
}

unsafe extern "C" fn unload(driver_object: PDRIVER_OBJECT) {
    kd_print_ln!("unloading driver %p", driver_object);
    unsafe { core::ptr::drop_in_place(&raw mut DRIVER) };
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe { win::KeBugCheck(0xbadbad) }
}

struct Allocator {}

unsafe impl Sync for Allocator {}

unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size() as ULONG_PTR;

        unsafe { win::ExAllocatePoolWithTag(NonPagedPoolNx, size, POOL_TAG) as *mut u8 }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        unsafe { win::ExFreePool(ptr as *mut c_void) };
    }
}

#[global_allocator]
static ALLOCATOR: Allocator = Allocator {};
