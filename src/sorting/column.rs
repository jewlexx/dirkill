use std::{
    convert::Infallible,
    sync::{atomic::AtomicBool, Arc},
};

use no_panic::no_panic;
use quork::{prelude::Flip, traits::flip::FlipImmut};

#[derive(Debug, Clone)]
pub struct Column(Arc<AtomicBool>);

impl Column {
    const NAME_BOOL: bool = false;
    const SIZE_BOOL: bool = true;

    #[no_panic]
    pub fn new(state: bool) -> Self {
        Self(Arc::new(AtomicBool::new(state)))
    }

    pub fn name() -> Self {
        Self::new(Self::NAME_BOOL)
    }

    pub fn size() -> Self {
        Self::new(Self::SIZE_BOOL)
    }

    pub fn is_name(&self) -> bool {
        !self.is_size()
    }

    pub fn is_size(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl Default for Column {
    fn default() -> Self {
        Self::name()
    }
}

impl PartialEq for Column {
    fn eq(&self, other: &Self) -> bool {
        self.is_name() == other.is_name()
    }
}

impl Eq for Column {}

impl Flip for Column {
    fn flipped(&self) -> Self {
        if self.is_name() {
            Self::size()
        } else {
            Self::name()
        }
    }
}

impl<'a> FlipImmut<'a, Column> for Column {
    type Error = Infallible;

    fn try_flip(&'a self) -> Result<(), Self::Error> {
        _ = self.0.try_flip();
        Ok(())
    }

    fn try_flipped(&'a self) -> Result<Column, Self::Error> {
        Ok(Flip::flipped(self))
    }
}
