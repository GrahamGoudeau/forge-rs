// CPU counters for this thread, user mode only, through perf_event_open. No crate, no perf tool needed.
use std::arch::asm;
pub const NAMES: [&str; 5] = ["cycles", "instructions", "branch misses", "L1d misses", "L1i misses"];
const EV: [(u32, u64); 5] = [(0, 0), (0, 1), (0, 5), (3, 1 << 16), (3, 1 | 1 << 16)];
unsafe fn sys(n: i64, a: i64, b: i64, c: i64, d: i64, e: i64) -> i64 { let r; asm!("syscall", inlateout("rax") n => r, in("rdi") a, in("rsi") b, in("rdx") c, in("r10") d, in("r8") e, lateout("rcx") _, lateout("r11") _); r }
pub struct Perf([i64; 5]);
impl Perf {
    pub fn new() -> Perf { let mut f = [-1; 5]; for (i, (t, c)) in EV.iter().enumerate() { let mut a = [0u64; 16]; a[0] = *t as u64 | (128u64 << 32); a[1] = *c; a[5] = 1 << 5 | 1 << 6; f[i] = unsafe { sys(298, a.as_ptr() as i64, 0, -1, -1, 0) }; } Perf(f) }
    pub fn open(&self) -> [bool; 5] { self.0.map(|x| x >= 0) }
    pub fn read(&self) -> [u64; 5] { let mut o = [0u64; 5]; for i in 0..5 { if self.0[i] >= 0 { unsafe { sys(0, self.0[i], &mut o[i] as *mut u64 as i64, 8, 0, 0); } } } o }
}
pub fn pin(cpu: usize) { let mut m = [0u64; 16]; m[cpu / 64] = 1 << (cpu % 64); unsafe { sys(203, 0, 128, m.as_ptr() as i64, 0, 0); } }
