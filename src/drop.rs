use std::{fs::File, path::PathBuf};

use crate::drop;

pub fn describe() {
    let _a = Droppable { name: "a" };

    // block A
    {
        let _b = Droppable { name: "b" };

        // block B
        {
            let _c = Droppable { name: "c" };
            let _d = Droppable { name: "d" };

            println!("Exiting block B");
        }

        println!("Just exited block B");
        println!("Exiting block A");
    }

    println!("Just exited block A");

    // Variable can be manually dropped using the `drop` function
    drop(_a);

    println!("end of the main function");

    // `_a` *won't* be `drop`ed again here, because it already has been
    // (manually) `drop`ed
}

struct Droppable {
    name: &'static str,
}

// This trivial implementation of `drop` adds a print to console.
impl Drop for Droppable {
    fn drop(&mut self) {
        println!("> Dropping {}", self.name);
    }
}

// For a more practical example, here’s how the Drop trait can be used to automatically clean up temporary files when they’re no longer needed

struct TempFile {
    file: File,
    path: PathBuf,
}

impl TempFile {
    fn new(path: PathBuf) -> std::io::Result<Self> {
        // Note: File::create() will overwrite existing files
        let file = File::create(&path)?;

        Ok(Self { file, path })
    }
}

// When TempFile is dropped:
// 1. First, our custom drop implementation runs. The file is still open at this point,
//    but we can remove it from the filesystem by path.
// 2. Then, after our drop returns, Rust automatically drops each field,
//    so File's drop runs and closes the file handle.

impl Drop for TempFile {
    fn drop(&mut self) {
        // Note: the File is still open here — field destructors run after this method.
        if let Err(e) = std::fs::remove_file(&self.path) {
            eprintln!("Failed to remove temporary file: {}", e);
        }

        println!("> Dropped temporary file: {:?}", self.path);

        // After this method returns, Rust will drop each field (including `file`),
        // which closes the underlying file handle.
    }
}

pub fn demonstrateFile() -> std::io::Result<()> {
    // Create a new scope to demonstrate drop behavior

    {
        let tmp = TempFile::new("test.txt".into());
        println!("Temporary file created");

        // File will be automatically cleaned up when temp goes out of scope
    }

    println!(" End of scope - file should be cleaned up");

    // We can also manually drop if needed
    let temp2 = TempFile::new("another_test.txt".into())?;
    drop(temp2); // Explicitly drop the file
    println!("Manually dropped file");

    Ok(())
}
