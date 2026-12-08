//! Selection model used by linked brushing and cross-view filtering.
//!
//! Selections use bitsets or predicates instead of materialized row lists so
//! that million-row datasets remain cheap to share between views.

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowSet {
    bits: Vec<u64>,
    len: usize,
    count: usize,
}

impl RowSet {
    pub fn new(len: usize) -> Self {
        Self {
            bits: vec![0; len.div_ceil(64)],
            len,
            count: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn insert(&mut self, index: usize) -> bool {
        if index >= self.len {
            return false;
        }
        let word = index / 64;
        let bit = index % 64;
        let mask = 1u64 << bit;
        if self.bits[word] & mask == 0 {
            self.bits[word] |= mask;
            self.count += 1;
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, index: usize) -> bool {
        if index >= self.len {
            return false;
        }
        let word = index / 64;
        let bit = index % 64;
        let mask = 1u64 << bit;
        if self.bits[word] & mask != 0 {
            self.bits[word] &= !mask;
            self.count -= 1;
            true
        } else {
            false
        }
    }

    pub fn contains(&self, index: usize) -> bool {
        index < self.len && (self.bits[index / 64] & (1u64 << (index % 64))) != 0
    }

    pub fn clear(&mut self) {
        self.bits.fill(0);
        self.count = 0;
    }

    pub fn iter_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.bits.iter().enumerate().flat_map(|(word_idx, word)| {
            let mut word = *word;
            std::iter::from_fn(move || {
                if word == 0 {
                    return None;
                }
                let bit = word.trailing_zeros() as usize;
                word &= word - 1;
                Some(word_idx * 64 + bit)
            })
        })
    }
}

/// A predicate-based selection. Only the variants needed by the current UI are
/// modelled; adding a new predicate is a non-breaking extension for scripts.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub enum SelectionExpr {
    Eq { column: String, value: String },
    NotEq { column: String, value: String },
    In { column: String, values: Vec<String> },
    IsNull { column: String },
    IsNotNull { column: String },
    And(Box<SelectionExpr>, Box<SelectionExpr>),
    Or(Box<SelectionExpr>, Box<SelectionExpr>),
    Not(Box<SelectionExpr>),
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub enum Selection {
    All,
    None,
    Rows(RowSet),
    Predicate(SelectionExpr),
}

impl Selection {
    pub fn contains(&self, row: usize) -> bool {
        match self {
            Self::All => true,
            Self::None => false,
            Self::Rows(set) => set.contains(row),
            Self::Predicate(_) => true,
        }
    }

    pub fn count(&self, universe: usize) -> usize {
        match self {
            Self::All => universe,
            Self::None => 0,
            Self::Rows(set) => set.count(),
            Self::Predicate(_) => universe,
        }
    }

    pub fn is_visual_selection(&self) -> bool {
        matches!(self, Self::Rows(_))
    }
}
