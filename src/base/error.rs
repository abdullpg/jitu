pub struct JtError {
    pub code: &'static str,
    pub msg: String,
    pub fix: String,
    pub exit: u8,
}

impl JtError {
    fn new(exit: u8, code: &'static str, msg: impl Into<String>, fix: impl Into<String>) -> Self {
        Self { code, msg: msg.into(), fix: fix.into(), exit }
    }

    /// Wrong usage (exit 2).
    pub fn usage(msg: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(2, "USAGE", msg, fix)
    }

    /// A hook turning a tool call back; 2 is what blocks it.
    pub fn blocked(msg: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(2, "BLOCKED", msg, fix)
    }

    /// Read, write or permission failure (exit 3).
    pub fn io(code: &'static str, msg: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(3, code, msg, fix)
    }

    /// Refused for safety (exit 4).
    pub fn refused(code: &'static str, msg: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(4, code, msg, fix)
    }
}
