//! The speech model holds about 700 MB. After a rest its pages leave RAM; a key press reads them back while he talks.
//! Once it came it stays loaded: a new load takes 5 to 6 s, more than most dictations.

use windows_sys::Win32::System::Memory::{PrefetchVirtualMemory, VirtualQuery, VirtualUnlock, MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_GUARD, PAGE_NOACCESS, WIN32_MEMORY_RANGE_ENTRY};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// The model lies in blocks of this size and more. What the pill, the volume keys and the rest need is in smaller ones.
const BIG: usize = 16 << 20;

/// Gives the RAM of the model back to Windows. Nothing is lost: each page returns when it is read. Never the whole process: the first
/// pill after that waited for each of its own pages to come back from the disk.
pub fn rest() {
    // Windows takes the pages of a block that was never locked out of RAM, and says that it was not locked.
    for r in own_memory().iter().filter(|r| r.NumberOfBytes >= BIG) { unsafe { VirtualUnlock(r.VirtualAddress, r.NumberOfBytes) }; }
}

/// Reads this process's own memory back in big pieces, far faster than one page fault at a time during the decode.
pub fn wake() {
    let ranges = own_memory();
    unsafe { PrefetchVirtualMemory(GetCurrentProcess(), ranges.len(), ranges.as_ptr(), 0) };
}

fn own_memory() -> Vec<WIN32_MEMORY_RANGE_ENTRY> {
    let (mut at, mut out) = (0usize, Vec::new());
    let mut m: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    while unsafe { VirtualQuery(at as _, &mut m, size_of::<MEMORY_BASIC_INFORMATION>()) } != 0 {
        if m.State == MEM_COMMIT && m.Type == MEM_PRIVATE && m.Protect & (PAGE_GUARD | PAGE_NOACCESS) == 0 {
            out.push(WIN32_MEMORY_RANGE_ENTRY { VirtualAddress: m.BaseAddress, NumberOfBytes: m.RegionSize });
        }
        at = m.BaseAddress as usize + m.RegionSize;
    }
    out
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::ProcessStatus::{K32QueryWorkingSetEx, PSAPI_WORKING_SET_EX_INFORMATION};

    /// This page is in RAM.
    fn there(at: *const u8) -> bool {
        let mut p: PSAPI_WORKING_SET_EX_INFORMATION = unsafe { std::mem::zeroed() };
        p.VirtualAddress = at as _;
        assert!(unsafe { K32QueryWorkingSetEx(super::GetCurrentProcess(), &raw mut p as _, size_of_val(&p) as u32) } != 0);
        unsafe { p.VirtualAttributes.Flags & 1 != 0 }
    }

    #[test]
    fn a_rest_takes_the_model_out_and_leaves_the_pill() {
        let (held, small) = (vec![7u8; 2 * super::BIG], vec![7u8; 1 << 20]);
        let middle = |v: &Vec<u8>| unsafe { v.as_ptr().add(v.len() / 2) };
        assert!(there(middle(&held)) && there(middle(&small)));
        super::rest();
        assert!(!there(middle(&held)) && there(middle(&small)));
        let at = held.as_ptr() as usize;
        let ranges = super::own_memory();
        assert!(ranges.iter().any(|r| (r.VirtualAddress as usize..r.VirtualAddress as usize + r.NumberOfBytes).contains(&at)));
        super::wake();
        assert!(held.iter().all(|&b| b == 7));
    }
}
