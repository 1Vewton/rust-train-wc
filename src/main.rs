mod file_manager;
mod cmd;
use crate::cmd::cmd_file::cmd_file;
use crate::file_manager::file_info::file_info;
use clap::Parser;

fn main() {
    let cli = cmd_file::CLI::parse();

    if let Some(file) = cli.file {
        match file {
            cmd_file::File::GetFileInfo{file_name} => {
                println!("Size: {}", file_info::get_file_size(file_name.clone()));
                println!("Lines: {}", file_info::get_file_lines(file_name.clone()));
            },
        }
    }
}
