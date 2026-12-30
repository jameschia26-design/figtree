use figtree_app::Shell;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

static CWD_LOCK: Mutex<()> = Mutex::new(());

pub fn cwd_lock() -> MutexGuard<'static, ()> {
    CWD_LOCK.lock().unwrap_or_else(|error| error.into_inner())
}

/// Opens the folder picker at a temporary directory without leaving the
/// process working directory moved for other tests in the binary.
pub fn open_company_picker_in_dir(shell: &mut Shell, dir: &Path) {
    let previous = std::env::current_dir().expect("current directory");
    std::env::set_current_dir(dir).expect("temporary directory");
    shell.open_company_picker();
    std::env::set_current_dir(previous).expect("restore directory");
}
