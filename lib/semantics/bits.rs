use alloc::vec;
use alloc::vec::Vec;

// snippet: Bits
/// A row of bits of a fixed width, packed in words, that counts in binary.
///
/// The row could be a plain integer for small widths, a `u64` up to
/// 64 atoms or a `u128` up to 128, with this general version past them.  We
/// keep the single general version: it is the simplest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Bits {
    /// The words, most significant first.
    words: Vec<u64>,
    /// The high bits of the first word that are not part of the row, fewer
    /// than 64 and always zero: the width is 64 per word, minus these.
    spare: usize,
}

impl Bits {
    /// The bits per word.
    const WORD: usize = 64;

    /// `width` bits, all zero.
    pub(crate) fn zeros(width: usize) -> Self {
        let count = width.div_ceil(Self::WORD);
        Self {
            words: vec![0; count],
            spare: count.saturating_mul(Self::WORD).saturating_sub(width),
        }
    }

    /// The bits, most significant first.
    pub(crate) fn iter(&self) -> impl Iterator<Item = bool> + '_ {
        self.words
            .iter()
            .flat_map(|word| {
                (0..u64::BITS)
                    .rev()
                    .map(move |bit| word.checked_shr(bit).is_some_and(|high| high & 1 == 1))
            })
            .skip(self.spare)
    }

    /// Adds one; past all ones the bits wrap to all zeros, and the answer is
    /// whether they did.
    pub(crate) fn increment(&mut self) -> bool {
        // Each word that overflows carries into the next, more significant,
        // one; a carry out of the first word wraps a row without spare bits.
        let carried_out = self.words.iter_mut().rev().all(|word| {
            let (sum, overflow) = word.overflowing_add(1);
            *word = sum;
            overflow
        });
        // Otherwise the carry may land in the spare bits.
        let used = u32::try_from(Self::WORD.saturating_sub(self.spare)).ok();
        match (self.words.first_mut(), used) {
            (Some(first), Some(bits))
                if first.checked_shr(bits).is_some_and(|spare| spare != 0) =>
            {
                *first = 0;
                true
            }
            (Some(_) | None, _) => carried_out,
        }
    }
}
// end snippet

#[cfg(test)]
mod tests {
    use super::Bits;

    /// The bits as 0 and 1, most significant first.
    fn digits(bits: &Bits) -> String {
        bits.iter().map(|bit| if bit { '1' } else { '0' }).collect()
    }

    #[test]
    fn three_bits_count_to_seven_then_wrap() {
        let mut bits = Bits::zeros(3);
        let mut seen = vec![digits(&bits)];
        let steps: usize = 7;
        for _ in 0..steps {
            assert!(!bits.increment());
            seen.push(digits(&bits));
        }
        assert_eq!(
            seen,
            ["000", "001", "010", "011", "100", "101", "110", "111"]
        );
        assert!(bits.increment());
        assert_eq!(digits(&bits), "000");
    }

    #[test]
    fn no_bits_wrap_at_once() {
        let mut bits = Bits::zeros(0);
        assert_eq!(digits(&bits), "");
        assert!(bits.increment());
    }

    /// 65 bits take two words: the carry crosses from one to the other, and
    /// the row wraps when the single bit of the first word overflows.
    #[test]
    fn the_carry_crosses_words() {
        let mut bits = Bits {
            words: vec![0, u64::MAX],
            spare: 63,
        };
        assert_eq!(bits.iter().count(), 65);
        assert!(!bits.increment());
        assert_eq!(digits(&bits), format!("1{}", "0".repeat(64)));
        bits.words = vec![1, u64::MAX];
        assert!(bits.increment());
        assert_eq!(bits, Bits::zeros(65));
    }

    /// 64 bits fill one word: the row wraps when the word overflows.
    #[test]
    fn a_full_word_wraps_on_overflow() {
        let mut bits = Bits {
            words: vec![u64::MAX],
            spare: 0,
        };
        assert_eq!(digits(&bits), "1".repeat(64));
        assert!(bits.increment());
        assert_eq!(bits, Bits::zeros(64));
    }
}
