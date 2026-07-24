mod file_manager;
mod cmd;
use crate::cmd::cmd_file::cmd_file;
use crate::file_manager::file_size::file_size;
use clap::Parser;

fn main() {
    let cli = cmd_file::CLI::parse();

    if let Some(file) = cli.file {
        match file {
            cmd_file::File::GetFileInfo{file_name} => {
                println!("Size: {}", file_size::get_file_size(file_name))
            },
        }
    }
}
