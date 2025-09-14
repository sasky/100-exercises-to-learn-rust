// Define a new `SaturatingU16` type that wraps a u16 and provides saturating arithmetic
// Saturating arithmetic means when you add numbers and would overflow, it stops at the maximum value
// instead of wrapping around (normal overflow) or panicking

// The derive macro automatically implements these traits for us:
// - Debug: allows printing with {:?} format
// - Clone: allows creating copies with .clone()
// - Copy: allows copying values automatically (since u16 is Copy)
// - PartialEq: allows comparing SaturatingU16 values with == and !=
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SaturatingU16 {
    value: u16, // The actual u16 value we're wrapping
}

// Implementation of From<u16> trait - allows converting u16 to SaturatingU16
// This enables: let sat = SaturatingU16::from(42u16) or let sat: SaturatingU16 = 42u16.into()
impl From<u16> for SaturatingU16 {
    fn from(value: u16) -> Self {
        Self { value } // Create a new SaturatingU16 with the given u16 value
    }
}

// Implementation of From<u8> trait - allows converting u8 to SaturatingU16
// This enables: let sat = SaturatingU16::from(42u8) or let sat: SaturatingU16 = 42u8.into()
impl From<u8> for SaturatingU16 {
    fn from(value: u8) -> Self {
        Self {
            value: value.into(), // Convert u8 to u16 (always safe, no overflow possible)
                                 // .into() here calls the standard library's From<u8> for u16
        }
    }
}

// Implementation of From<&u16> trait - allows converting a reference to u16 to SaturatingU16
// This enables: let sat = SaturatingU16::from(&42u16) or let sat: SaturatingU16 = (&42u16).into()
impl From<&u16> for SaturatingU16 {
    fn from(value: &u16) -> Self {
        (*value).into() // Dereference the reference to get the u16 value, then convert it
                        // This calls the From<u16> implementation we defined above
    }
}

// Implementation of From<&u8> trait - allows converting a reference to u8 to SaturatingU16
// This enables: let sat = SaturatingU16::from(&42u8) or let sat: SaturatingU16 = (&42u8).into()
impl From<&u8> for SaturatingU16 {
    fn from(value: &u8) -> Self {
        (*value).into() // Dereference the reference to get the u8 value, then convert it
                        // This calls the From<u8> implementation we defined above
    }
}

// Implementation of Add trait for SaturatingU16 + SaturatingU16
// This enables: saturating_a + saturating_b
impl std::ops::Add for SaturatingU16 {
    type Output = SaturatingU16; // Result type when adding two SaturatingU16s

    fn add(self, rhs: Self) -> Self::Output {
        self + rhs.value // Delegate to the Add<u16> implementation below
                         // This is clever: instead of repeating the logic, reuse the u16 addition
    }
}

// Implementation of Add trait for SaturatingU16 + &SaturatingU16 (reference)
// This enables: saturating_a + &saturating_b
impl std::ops::Add<&SaturatingU16> for SaturatingU16 {
    type Output = SaturatingU16; // Result type when adding SaturatingU16 + reference to SaturatingU16

    fn add(self, rhs: &SaturatingU16) -> Self::Output {
        self + *rhs // Dereference the reference to get the SaturatingU16 value
                    // Then call the Add<SaturatingU16> implementation above
    }
}

// Implementation of Add trait for SaturatingU16 + u16
// This enables: saturating_a + 42u16
// This is the CORE implementation where the actual saturating arithmetic happens
impl std::ops::Add<u16> for SaturatingU16 {
    type Output = Self; // Result type is SaturatingU16

    fn add(self, rhs: u16) -> Self::Output {
        let sum = self.value.saturating_add(rhs); // The key: saturating_add prevents overflow!
                                                  // If self.value + rhs > u16::MAX, result = u16::MAX
        Self { value: sum } // Wrap the result in a new SaturatingU16
    }
}

// Implementation of Add trait for SaturatingU16 + &u16 (reference to u16)
// This enables: saturating_a + &42u16
impl std::ops::Add<&u16> for SaturatingU16 {
    type Output = SaturatingU16; // Result type is SaturatingU16

    fn add(self, rhs: &u16) -> Self::Output {
        self + *rhs // Dereference the reference to get the u16 value
                    // Then call the Add<u16> implementation above
    }
}

// Implementation of PartialEq trait for comparing SaturatingU16 with u16
// This enables: saturating_a == 42u16 or saturating_a != 42u16
// Note: We already get SaturatingU16 == SaturatingU16 from the #[derive(PartialEq)] above
impl PartialEq<u16> for SaturatingU16 {
    fn eq(&self, other: &u16) -> bool {
        self.value == *other // Compare the inner u16 value with the dereferenced u16
                             // *other dereferences the &u16 to get the u16 value
    }
}

// Key insights about this implementation:
// 1. We have multiple From implementations to handle different input types
// 2. We have multiple Add implementations for different right-hand side types
// 3. The core logic is in Add<u16> - other Add implementations delegate to it
// 4. We use saturating_add() to prevent overflow - values cap at u16::MAX instead of wrapping
// 5. The #[derive] macro automatically implements Debug, Clone, Copy, and PartialEq for same types
// 6. We manually implement PartialEq<u16> for cross-type comparison
