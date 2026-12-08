//! Small LRU cache for wafer maps (capacity 10, matching the original).

use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::time::SystemTime;

use crate::model::WaferMapData;

pub struct WaferCache {
    max_size: usize,
    map: HashMap<String, (SystemTime, WaferMapData)>,
    order: VecDeque<String>,
}

impl Default for WaferCache {
    fn default() -> Self {
        Self::new(10)
    }
}

impl WaferCache {
    pub fn new(max_size: usize) -> Self {
        Self {
            max_size: max_size.max(1),
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn key(path: impl AsRef<Path>) -> String {
        let path = path.as_ref();
        let mtime = std::fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("{}|{}", path.to_string_lossy(), mtime)
    }

    pub fn get(&mut self, path: impl AsRef<Path>) -> Option<WaferMapData> {
        let key = Self::key(path);
        let value = self.map.get(&key).map(|(_, map)| map.clone())?;
        self.touch(&key);
        Some(value)
    }

    pub fn put(&mut self, path: impl AsRef<Path>, map: WaferMapData) {
        let key = Self::key(path);
        self.map.insert(key.clone(), (SystemTime::now(), map));
        self.touch(&key);
        while self.map.len() > self.max_size {
            if let Some(old) = self.order.pop_front() {
                self.map.remove(&old);
            } else {
                break;
            }
        }
    }

    pub fn invalidate(&mut self, path: impl AsRef<Path>) {
        let key = Self::key(path);
        self.map.remove(&key);
        self.order.retain(|k| k != &key);
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }

    fn touch(&mut self, key: &str) {
        self.order.retain(|k| k != key);
        self.order.push_back(key.to_string());
    }
}
