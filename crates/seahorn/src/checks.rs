#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "clap", derive(clap::Args))]
pub struct Checks {
    /// Instrument loads and stores for NULL dereferences. Implies --raw.
    #[cfg_attr(feature = "clap", arg(long))]
    pub null_check: bool,
    /// Check memory accesses against allocation bounds. Implies --raw.
    #[cfg_attr(feature = "clap", arg(long))]
    pub bounds_check: bool,
}

impl Checks {
    pub fn any_enabled(&self) -> bool {
        self.null_check || self.bounds_check
    }
}
