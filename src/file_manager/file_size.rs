pub mod file_size {
    use std::fs;
    use std::path;

    // get_file_size gets the size of the file
    pub fn get_file_size(
        file_path: String,
    ) -> u64 {
        let path = path::Path::new(&file_path);
        let metadata = fs::metadata(path);
        match metadata {
            Ok(metadata) => metadata.len(),
            Err(_) => 0
        }
    }
}
