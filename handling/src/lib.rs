use std::path::Path;
use std::fs::OpenOptions;
use std::io::Write;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
   let mut fille = OpenOptions::new().append(true).create(true).open(path).unwrap();
   fille.write_all(content.as_bytes()).unwrap()
}