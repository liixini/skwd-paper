#![cfg(test)]

use super::{deny_filter, deny_filter_with_network};

const X32_GUARD: usize = if cfg!(target_arch = "x86_64") { 2 } else { 0 };

#[test]
fn filter_shape() {
    let program = deny_filter(&[libc::SYS_execve, libc::SYS_ptrace]);
    assert_eq!(program.len(), 4 + X32_GUARD + 2 * 2 + 6);
    assert_eq!(program[0].k, 4);
    assert_eq!(program[3].k, 0);
    assert_eq!(program[4 + X32_GUARD].k, libc::SYS_execve as u32);
    assert_eq!(program[6 + X32_GUARD].k, libc::SYS_ptrace as u32);
    assert_eq!(program[program.len() - 2].k, libc::SECCOMP_RET_ALLOW);
}

#[test]
fn network_filter_does_not_gate_inet_sockets() {
    let program = deny_filter_with_network(&[libc::SYS_execve], true);
    assert_eq!(program.len(), 4 + X32_GUARD + 2 + 1);
    assert_eq!(program[program.len() - 1].k, libc::SECCOMP_RET_ALLOW);
    assert!(!program.iter().any(|instruction| instruction.k == libc::SYS_socket as u32));
}

#[cfg(target_os = "linux")]
fn socket_probe(filter: &[libc::sock_filter]) -> i32 {
    unsafe {
        let pid = libc::fork();
        if pid < 0 {
            return -1;
        }
        if pid == 0 {
            if super::apply(filter, false, None).is_err() {
                libc::_exit(10);
            }
            let fd = libc::syscall(libc::SYS_socket, libc::AF_INET, libc::SOCK_STREAM, 0) as i32;
            if fd >= 0 {
                libc::close(fd);
                libc::_exit(0);
            }
            let error = *libc::__errno_location();
            libc::_exit(if error == libc::EPERM { 1 } else { 2 });
        }
        let mut status = 0;
        if libc::waitpid(pid, &mut status, 0) < 0 {
            return -1;
        }
        if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else { -1 }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn inet_socket_probe() {
    assert_eq!(socket_probe(&deny_filter(&[])), 1);
    assert_eq!(socket_probe(&deny_filter_with_network(&[], true)), 0);
}

#[test]
fn socket_gate_inet() {
    let program = deny_filter(&[]);
    let socket_jump = &program[4 + X32_GUARD];
    assert_eq!(socket_jump.k, libc::SYS_socket as u32);
    assert_eq!(program[6 + X32_GUARD].k, libc::AF_INET as u32);
    assert_eq!(program[7 + X32_GUARD].k, libc::AF_INET6 as u32);
}

#[cfg(target_arch = "x86_64")]
#[test]
fn x32_abi_denied() {
    let program = deny_filter(&[libc::SYS_execve]);
    let guard = &program[4];
    assert_eq!(guard.code, 0x05 | 0x30);
    assert_eq!(guard.k, 0x4000_0000);
    assert_eq!((guard.jt, guard.jf), (0, 1));
    assert_eq!(
        program[5].k,
        libc::SECCOMP_RET_ERRNO | (libc::EPERM as u32 & libc::SECCOMP_RET_DATA)
    );
}
