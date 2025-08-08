use std::env;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

const DEFAULT_CACHE_FILE: &str = "~/jump.txt";
const MAX_MRU_ENTRIES: usize = 10;

pub struct MruCache {
    cache_file: String,
    paths: Vec<String>,
}

impl MruCache {
    pub fn load() -> MruCache {
        let cache_file = MruCache::expand_tilde(&MruCache::get_cache_file());
        let paths = MruCache::load_cache_file(&cache_file);

        MruCache { cache_file, paths }
    }

    pub fn get_all_paths(&self) -> Vec<String> {
        self.paths.clone()
    }

    pub fn get_matching_paths(&self, pattern: &str) -> Vec<String> {
        self.paths
            .iter()
            .filter(|p| p.contains(pattern))
            .cloned()
            .collect()
    }

    pub fn add_to_cache(&mut self, path: String) {
        self.paths.retain(|p| p != &path);
        self.paths.insert(0, path);
        if self.paths.len() > MAX_MRU_ENTRIES {
            self.paths.truncate(MAX_MRU_ENTRIES);
        }
    }

    pub fn write_mru_file(&self) {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.cache_file)
            .expect("Failed to open cache file for writing.");
        for line in &self.paths {
            writeln!(file, "{}", line).expect("Failed to write to cache file.");
        }
    }

    #[allow(clippy::lines_filter_map_ok)]
    fn load_cache_file(file: &String) -> Vec<String> {
        if !Path::new(file).exists() {
            return vec![];
        }

        let file = File::open(file).expect("Failed to open cache file.");
        BufReader::new(file)
            .lines()
            .filter_map(|line| line.ok())
            .collect()
    }

    fn get_cache_file() -> String {
        env::var("JUMP_CACHE").unwrap_or_else(|_| DEFAULT_CACHE_FILE.to_string())
    }

    fn expand_tilde(path: &str) -> String {
        match path.starts_with("~/") {
            false => path.to_string(),
            true => path.replacen("~", &MruCache::home_dir(), 1),
        }
    }

    fn home_dir() -> String {
        env::var("HOME").unwrap_or_else(|_| ".".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_add_to_cache() {
        let mut cache = MruCache {
            cache_file: "".to_string(),
            paths: vec![],
        };

        // Test adding a new path
        cache.add_to_cache("/home/user/foo".to_string());
        assert_eq!(cache.paths, vec!["/home/user/foo"]);

        // Test adding another path
        cache.add_to_cache("/home/user/bar".to_string());
        assert_eq!(cache.paths, vec!["/home/user/bar", "/home/user/foo"]);

        // Test adding an existing path (should move to front)
        cache.add_to_cache("/home/user/foo".to_string());
        assert_eq!(cache.paths, vec!["/home/user/foo", "/home/user/bar"]);

        // Test cache limit
        for i in 0..MAX_MRU_ENTRIES + 2 {
            cache.add_to_cache(format!("/tmp/{}", i));
        }
        assert_eq!(cache.paths.len(), MAX_MRU_ENTRIES);
        assert_eq!(cache.paths[0], "/tmp/11");
        assert_eq!(cache.paths[MAX_MRU_ENTRIES - 1], "/tmp/2");
    }

    #[test]
    fn test_get_matching_paths() {
        let cache = MruCache {
            cache_file: "".to_string(),
            paths: vec![
                "/home/user/foo".to_string(),
                "/home/user/bar".to_string(),
                "/home/other/baz".to_string(),
            ],
        };

        assert_eq!(
            cache.get_matching_paths("foo"),
            vec!["/home/user/foo".to_string()]
        );
        assert_eq!(
            cache.get_matching_paths("bar"),
            vec!["/home/user/bar".to_string()]
        );
        assert_eq!(
            cache.get_matching_paths("user"),
            vec!["/home/user/foo".to_string(), "/home/user/bar".to_string()]
        );
        assert_eq!(
            cache.get_matching_paths("/home"),
            vec![
                "/home/user/foo".to_string(),
                "/home/user/bar".to_string(),
                "/home/other/baz".to_string()
            ]
        );
        assert!(cache.get_matching_paths("qux").is_empty());
    }

    #[test]
    fn test_expand_tilde() {
        // This test is sensitive to the HOME env var.
        // We will manually set it to a known value.
        let original_home = env::var("HOME");
        env::set_var("HOME", "/home/testuser");

        assert_eq!(MruCache::expand_tilde("~/foo"), "/home/testuser/foo");
        assert_eq!(MruCache::expand_tilde("/foo/bar"), "/foo/bar");
        assert_eq!(MruCache::expand_tilde(""), "");

        // Restore original HOME value
        if let Ok(val) = original_home {
            env::set_var("HOME", val);
        } else {
            env::remove_var("HOME");
        }
    }

    #[test]
    fn test_read_write_mru_file() {
        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().to_str().unwrap().to_string();

        let cache = MruCache {
            cache_file: temp_path.clone(),
            paths: vec![
                "/home/user/foo".to_string(),
                "/home/user/bar".to_string(),
            ],
        };

        cache.write_mru_file();

        let loaded_paths = MruCache::load_cache_file(&temp_path);
        assert_eq!(loaded_paths, cache.paths);
    }
}
