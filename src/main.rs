#![no_std]
#![no_main]

use core::arch::asm;
use core::mem::MaybeUninit;
use core::panic::PanicInfo;
use core::ptr::null_mut;

#[repr(C)]
pub struct Sigsys {
    pub call_addr: *mut core::ffi::c_void, // void *
    pub syscall: i32,                      // int
    pub arch: u32,                         // unsigned int
}

#[unsafe(no_mangle)]
pub extern "C" fn main() {
    let mut command: [MaybeUninit<u8>; 255] = unsafe { MaybeUninit::uninit().assume_init() };

    let command_ptr = command.as_mut_ptr() as *mut u8;
    let command: &mut [u8; 255] = unsafe { &mut *command_ptr.cast() };
    let mut fork_result;
    loop {
        write(b"$ ");
        let count = read(command);
        unsafe {
            *command.get_unchecked_mut(count - 1) = 0;
        }
        fork_result = fork();
        if fork_result == 0 {
            execve(command);
            break;
        } else {
            waitid();
        }
    }
    _exit(0);
}

#[inline]
fn _exit(code: i64) {
    unsafe {
        asm!(
            "mov rax, 60",
            "syscall",
            lateout("rax") _,
            in("rdi") code,
        )
    }
}

#[inline]
fn waitid() {
    let sig: Sigsys = Sigsys {
        call_addr: null_mut(),
        syscall: 0,
        arch: 0,
    };
    unsafe {
        asm!(
            "mov rax, 247",
            "syscall",
            lateout("rax") _,
            in("rdi") 0,
            in("rsi") 0,
            in("rdx") &sig,
            in("r10") 4,
            in("r8") 0,
        )
    }
}

#[inline]
fn fork() -> i64 {
    let fork_result: i64;
    unsafe {
        asm!(
            "mov rax, 57",
            "syscall",
            lateout("rax") fork_result
        )
    }
    fork_result
}

#[inline]
fn execve(command: &[u8]) {
    unsafe {
        asm!(
            "mov rax, 59",
            "syscall",
            in("rdi") command.as_ptr(),
            in("rsi") 0,
            in("rdx") 0,
            lateout("rax") _
        )
    }
}

#[inline]
fn write(command: &[u8]) {
    unsafe {
        asm!(
            "mov rax, 1",
            "syscall",
            in("rdi") 1,
            in("rsi") command.as_ptr(),
            in("rdx") command.len(),
            lateout("rax") _
        )
    }
}

#[inline]
fn read(command: &mut [u8]) -> usize {
    let count: usize;
    unsafe {
        asm!(
            "mov rax, 0",
            "syscall",
            in("rdi") 0,
            in("rsi") command.as_mut_ptr(),
            in("rdx") command.len(),
            lateout("rax") count
        )
    }
    count
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
