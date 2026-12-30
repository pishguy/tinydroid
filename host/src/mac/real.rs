//! What macOS says about the computer (crate::real).
use std::ffi::CStr;

fn ask(n: &CStr, b: &mut [u8]) -> Option<usize> {
    let mut l = b.len();
    let r = unsafe { libc::sysctlbyname(n.as_ptr(), b.as_mut_ptr() as *mut _, &mut l, std::ptr::null_mut(), 0) };
    (r == 0).then_some(l)
}
/// macOS has no namespaces that keep programs of one container from the computer: nothing says apart.
pub fn apart() -> Option<String> { None }
/// Does the computer have one of these names? (`hw.model`)
pub fn case(names: &[&str]) -> bool {
    let mut b = [0u8; 64];
    let l = ask(c"hw.model", &mut b).unwrap_or(0);
    let s = std::str::from_utf8(&b[..l]).unwrap_or("").trim_end_matches('\0');
    names.contains(&s)
}
/// Is this macOS in a virtual machine? The kernel says so itself: 1 in a virtual machine, 0 on the computer.
pub fn guest() -> Option<String> {
    let mut v = 0i32;
    let n = ask(c"kern.hv_vmm_present", unsafe { std::slice::from_raw_parts_mut(&mut v as *mut i32 as *mut u8, 4) });
    (n.is_some() && v != 0).then(|| "virtual machine, kern.hv_vmm_present".into())
}
/// The parts of the computer: macOS has no /sys to read them from.
pub fn parts() -> Vec<[u16; 4]> { vec![] }
