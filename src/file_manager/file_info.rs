pub mod file_info {
    use std::fs;
    use std::path;
    use std::io;
    use std::io::BufRead;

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

    // get_file_lines gets the total lines of the file
    pub fn get_file_lines(
        file_path: String,
    ) -> u64 {
        let path = path::Path::new(file_path.as_str());
        let file = fs::File::open(path).expect(
            format!("Failed to read the file {}", file_path).as_str(),
        );
        let reader = io::BufReader::new(file);
        let mut result: u64 = 0;
        for _ in reader.lines() {
            result += 1;
        }
        result
    }
}
