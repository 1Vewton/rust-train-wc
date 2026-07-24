pub mod cmd_file {
    use clap::{Parser, Subcommand};

    // CLI Defines the CLI application
    #[derive(Parser)]
    #[command(name="fileManager", author="1Vewton", about="A CLI tool showing file info")]
    pub struct CLI {
        #[command(subcommand)]
        pub file: Option<File>,
    }

    #[derive(Subcommand)]
    pub enum File{
        // Get file info
        GetFileInfo {
            #[arg(short, long)]
            file_name: String,
        },
    }
}
