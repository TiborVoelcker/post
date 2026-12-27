//! Defines the [`OneTimeWarning`].

/// A warning which is only printed the first time.
#[derive(Debug, Default, Clone)]
pub struct OneTimeWarning {
    /// Whether the warning was printed already.
    printed: bool,
}

impl OneTimeWarning {
    /// Prints the message to stderr, unless a message was printed before.
    pub fn print(&mut self, message: &str) {
        if !self.printed {
            eprintln!("Warning: {message}");
            self.printed = true;
        }
    }
}
