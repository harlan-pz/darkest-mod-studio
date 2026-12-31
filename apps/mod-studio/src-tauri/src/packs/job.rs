use super::*;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

pub(super) const CANCELLED: &str = "已取消传输";
#[derive(Default)]
pub(super) struct Control {
    pub id: u64,
    pub stop: AtomicBool,
    pub status: Mutex<Value>,
}
#[derive(Default)]
pub(super) struct Job {
    pub control: Arc<Control>,
    phase: &'static str,
    item: String,
    bytes: u64,
    total: u64,
    count: usize,
    last: Option<Instant>,
}
impl Job {
    pub fn new(id: u64) -> Self {
        Self {
            control: Arc::new(Control {
                id,
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    pub fn phase(&mut self, phase: &'static str, total: u64) -> R<()> {
        self.phase = phase;
        self.total = total;
        self.bytes = 0;
        self.count = 0;
        self.last = None;
        self.item.clear();
        self.advance(0)
    }
    pub fn item(&mut self, name: &str) -> R<()> {
        self.item.clear();
        self.item.push_str(name);
        self.advance(0)
    }
    pub fn file(&mut self) -> R<()> {
        self.count += 1;
        self.advance(0)
    }
    pub fn check(&self) -> R<()> {
        if self.control.stop.load(Ordering::Relaxed) {
            return Err(CANCELLED.into());
        }
        Ok(())
    }
    pub fn advance(&mut self, n: u64) -> R<()> {
        self.check()?;
        self.bytes += n;
        if self.last.is_none_or(|t| t.elapsed().as_millis() >= 120) {
            self.last = Some(Instant::now());
            *self.control.status.lock().map_err(err)? = json!({"phase":self.phase,"item":self.item,"bytes":self.bytes,"total":self.total,"count":self.count});
        }
        Ok(())
    }
}

pub(super) fn available(dir: &Path) -> R<u64> {
    let mut free = 0;
    let path = windows::core::HSTRING::from(dir.as_os_str());
    // The path lives for the call, and the output points to a writable u64.
    unsafe { GetDiskFreeSpaceExW(&path, Some(&mut free), None, None) }.map_err(err)?;
    Ok(free)
}
pub(super) fn space(dir: &Path, bytes: u64) -> R<()> {
    let free = available(dir)?;
    if free < bytes {
        return Err(format!(
            "磁盘空间不足 · {} ({:.2} GiB / {:.2} GiB)",
            dir.display(),
            free as f64 / 1073741824.,
            bytes as f64 / 1073741824.
        ));
    }
    Ok(())
}
