use block2::RcBlock;
use dispatch2::{
    DispatchObject, DispatchQueue, DispatchRetained, DispatchSource,
    dispatch_source_memorypressure_flags_t, dispatch_source_type_s,
};
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressureLevel {
    Normal,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryFootprint {
    pub resident_bytes: u64,
    pub phys_footprint_bytes: u64,
}

unsafe extern "C" {
    static _dispatch_source_type_memorypressure: dispatch_source_type_s;
}

/// Active GCD `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` listener.
/// Delivers macOS kernel memory-pressure notifications so Vitro can shrink or purge
/// its thumbnail LRU cache and inactive preview buffers immediately.
pub struct MemoryPressureMonitor {
    source: DispatchRetained<DispatchSource>,
    rx: Receiver<MemoryPressureLevel>,
}

impl MemoryPressureMonitor {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::channel();
        let queue = DispatchQueue::global_queue(dispatch2::GlobalQueueIdentifier::Priority(
            dispatch2::DispatchQueueGlobalPriority::Default,
        ));

        let mask = (dispatch_source_memorypressure_flags_t::DISPATCH_MEMORYPRESSURE_WARN.0
            | dispatch_source_memorypressure_flags_t::DISPATCH_MEMORYPRESSURE_CRITICAL.0)
            as usize;

        let source = unsafe {
            let ty = &raw const _dispatch_source_type_memorypressure as *mut dispatch_source_type_s;
            DispatchSource::new(ty, 0, mask, Some(&queue))
        };

        let source_ptr = (&*source as *const DispatchSource) as usize;
        let block = RcBlock::new(move || {
            let src = unsafe { &*(source_ptr as *const DispatchSource) };
            let flags = src.data();
            let critical =
                dispatch_source_memorypressure_flags_t::DISPATCH_MEMORYPRESSURE_CRITICAL.0 as usize;
            let warn =
                dispatch_source_memorypressure_flags_t::DISPATCH_MEMORYPRESSURE_WARN.0 as usize;
            let level = if (flags & critical) != 0 {
                MemoryPressureLevel::Critical
            } else if (flags & warn) != 0 {
                MemoryPressureLevel::Warning
            } else {
                MemoryPressureLevel::Normal
            };
            let _ = tx.send(level);
        });

        unsafe {
            source.set_event_handler_with_block(RcBlock::as_ptr(&block));
        }
        // Keep the block alive for the lifetime of the dispatch source.
        std::mem::forget(block);
        source.resume();

        Self { source, rx }
    }

    /// Non-blocking drain of pending memory pressure notifications.
    pub fn poll_highest(&self) -> Option<MemoryPressureLevel> {
        let mut highest: Option<MemoryPressureLevel> = None;
        while let Ok(level) = self.rx.try_recv() {
            highest = Some(match (highest, level) {
                (_, MemoryPressureLevel::Critical) | (Some(MemoryPressureLevel::Critical), _) => {
                    MemoryPressureLevel::Critical
                }
                (_, MemoryPressureLevel::Warning) | (Some(MemoryPressureLevel::Warning), _) => {
                    MemoryPressureLevel::Warning
                }
                _ => MemoryPressureLevel::Normal,
            });
        }
        highest
    }
}

impl Drop for MemoryPressureMonitor {
    fn drop(&mut self) {
        self.source.cancel();
    }
}

/// Query current process resident memory (`ru_maxrss` / `mach task_info` `TASK_VM_INFO`).
pub fn process_memory_footprint() -> MemoryFootprint {
    #[repr(C)]
    #[derive(Default)]
    struct TaskVmInfo {
        virtual_size: u64,
        region_count: i32,
        page_size: i32,
        resident_size: u64,
        resident_size_peak: u64,
        device: u64,
        device_peak: u64,
        internal: u64,
        internal_peak: u64,
        external: u64,
        external_peak: u64,
        reusable: u64,
        reusable_peak: u64,
        purgeable_volatile_pmap: u64,
        purgeable_volatile_resident: u64,
        purgeable_volatile_virtual: u64,
        compressed: u64,
        compressed_peak: u64,
        compressed_lifetime: u64,
        phys_footprint: u64,
    }

    const TASK_VM_INFO: u32 = 22;
    unsafe extern "C" {
        fn mach_task_self() -> u32;
        fn task_info(
            target_task: u32,
            flavor: u32,
            task_info_out: *mut libc::c_int,
            task_info_out_cnt: *mut u32,
        ) -> i32;
    }

    let mut info = TaskVmInfo::default();
    let mut count = (std::mem::size_of::<TaskVmInfo>() / std::mem::size_of::<i32>()) as u32;
    let kr = unsafe {
        task_info(
            mach_task_self(),
            TASK_VM_INFO,
            (&mut info as *mut TaskVmInfo).cast(),
            &mut count,
        )
    };
    if kr == 0 {
        MemoryFootprint {
            resident_bytes: info.resident_size,
            phys_footprint_bytes: info.phys_footprint,
        }
    } else {
        MemoryFootprint::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_pressure_monitor_starts_and_reads_footprint() {
        let monitor = MemoryPressureMonitor::start();
        let _ = monitor.poll_highest();
        let fp = process_memory_footprint();
        assert!(fp.resident_bytes > 0);
        assert!(fp.phys_footprint_bytes > 0);
    }
}
