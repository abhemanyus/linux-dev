#![no_std]
#![no_main]

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

global_asm!(
    r#"
    .global memset
memset:
    test    rdx, rdx          # if len == 0, return
    je      .done

    mov     al, sil           # copy fill byte (2nd arg, low 8 bits of RSI)
    mov     rax, rdi          # save dst for return

    cld                       # clear direction flag
    rep stosb                 # store AL into [RDI], RCX times
.done:
    ret
"#
);

#[repr(C)]
#[derive(Default)]
pub struct Siginfo {
    pub si_signo: i32,
    pub si_errno: i32,
    pub si_code: i32,
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() {
    let mut command = [0u8; 255];

    let mut fork_result;
    loop {
        write(b"$ ");
        let count = read(&mut command);
        if let Some(last) = command.get_mut(count.wrapping_sub(1)) {
            *last = 0;
        }
        fork_result = fork();
        if fork_result == 0 {
            execve(&command);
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
    let sig = Siginfo::default();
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
fn write(out: &[u8]) {
    unsafe {
        asm!(
            "mov rax, 1",
            "syscall",
            in("rdi") 1,
            in("rsi") out.as_ptr(),
            in("rdx") out.len(),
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
