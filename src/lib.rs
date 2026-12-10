// SPDX-License-Identifier: GPL-3.0-or-later
//! expand — convert tabs to spaces (GNU expand-compatible).
//!
//! Faithful port of GNU coreutils `expand.c` + `expand-common.c`:
//! tab-stop lists with `/` extend and `+` increment suffixes,
//! `-i` initial-only conversion, backspace column tracking.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Tab-stop specification shared by expand/unexpand (expand-common.c).
#[derive(Debug, Default, Clone)]
pub struct TabStops {
    tab_size: u64,
    tab_list: Vec<u64>,
    extend_size: u64,
    increment_size: u64,
}

/// Errors from tab-stop parsing/validation.
#[derive(Debug, thiserror::Error)]
pub enum TabError {
    /// A '/' or '+' specifier appeared after digits started.
    #[error("'/' specifier not at start of number: \u{2018}{0}\u{2019}")]
    SlashNotAtStart(String),
    /// '+' specifier appeared after digits started.
    #[error("'+' specifier not at start of number: \u{2018}{0}\u{2019}")]
    PlusNotAtStart(String),
    /// Invalid character in the tab-stop list.
    #[error("tab size contains invalid character(s): \u{2018}{0}\u{2019}")]
    InvalidChars(String),
    /// Numeric overflow in a tab stop.
    #[error("tab stop is too large \u{2018}{0}\u{2019}")]
    TooLarge(String),
    /// '/' used more than once.
    #[error("'/' specifier only allowed with the last value")]
    ExtendTwice,
    /// '+' used more than once.
    #[error("'+' specifier only allowed with the last value")]
    IncrementTwice,
    /// A tab stop of zero.
    #[error("tab size cannot be 0")]
    Zero,
    /// Stops must strictly increase.
    #[error("tab sizes must be ascending")]
    NotAscending,
    /// '/' and '+' are mutually exclusive.
    #[error("'/' specifier is mutually exclusive with '+'")]
    MutuallyExclusive,
}

impl TabStops {
    /// Empty spec; finalize() applies the default of 8.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an explicit tab stop (column number, first column is 0).
    pub fn add_stop(&mut self, tabval: u64) {
        self.tab_list.push(tabval);
    }

    /// Parse a `-t` argument: comma/blank separated stops, with `/N`
    /// (extend) and `+N` (increment) suffix entries.
    pub fn parse(&mut self, stops: &str) -> Result<(), TabError> {
        let b = stops.as_bytes();
        let mut i = 0;
        let mut have_tabval = false;
        let mut tabval: u64 = 0;
        let mut extend_tabval = false;
        let mut increment_tabval = false;
        let mut num_start = 0usize;
        let ok = true;

        while i < b.len() {
            let ch = b[i];
            if ch == b',' || ch == b' ' || ch == b'\t' {
                if have_tabval {
                    if extend_tabval {
                        self.set_extend(tabval)?;
                    } else if increment_tabval {
                        self.set_increment(tabval)?;
                    } else {
                        self.add_stop(tabval);
                    }
                    have_tabval = false;
                }
            } else if ch == b'/' {
                if have_tabval {
                    return Err(TabError::SlashNotAtStart(stops[i..].to_string()));
                }
                extend_tabval = true;
                increment_tabval = false;
            } else if ch == b'+' {
                if have_tabval {
                    return Err(TabError::PlusNotAtStart(stops[i..].to_string()));
                }
                increment_tabval = true;
                extend_tabval = false;
            } else if ch.is_ascii_digit() {
                if !have_tabval {
                    tabval = 0;
                    have_tabval = true;
                    num_start = i;
                }
                let d = (ch - b'0') as u64;
                match tabval.checked_mul(10).and_then(|v| v.checked_add(d)) {
                    Some(v) => tabval = v,
                    None => {
                        let len = stops[num_start..]
                            .bytes()
                            .take_while(|c| c.is_ascii_digit())
                            .count();
                        return Err(TabError::TooLarge(
                            stops[num_start..num_start + len].to_string(),
                        ));
                    }
                }
            } else {
                return Err(TabError::InvalidChars(stops[i..].to_string()));
            }
            i += 1;
        }
        let _ = ok;
        if have_tabval {
            if extend_tabval {
                self.set_extend(tabval)?;
            } else if increment_tabval {
                self.set_increment(tabval)?;
            } else {
                self.add_stop(tabval);
            }
        }
        Ok(())
    }

    fn set_extend(&mut self, tabval: u64) -> Result<(), TabError> {
        if self.extend_size != 0 {
            return Err(TabError::ExtendTwice);
        }
        self.extend_size = tabval;
        Ok(())
    }

    fn set_increment(&mut self, tabval: u64) -> Result<(), TabError> {
        if self.increment_size != 0 {
            return Err(TabError::IncrementTwice);
        }
        self.increment_size = tabval;
        Ok(())
    }

    /// Validate stops and resolve the effective mode (finalize_tab_stops).
    pub fn finalize(&mut self) -> Result<(), TabError> {
        let mut prev = 0u64;
        for &t in &self.tab_list {
            if t == 0 {
                return Err(TabError::Zero);
            }
            if t <= prev {
                return Err(TabError::NotAscending);
            }
            prev = t;
        }
        if self.increment_size != 0 && self.extend_size != 0 {
            return Err(TabError::MutuallyExclusive);
        }
        if self.tab_list.is_empty() {
            self.tab_size = if self.extend_size != 0 {
                self.extend_size
            } else if self.increment_size != 0 {
                self.increment_size
            } else {
                8
            };
        } else if self.tab_list.len() == 1 && self.extend_size == 0 && self.increment_size == 0 {
            self.tab_size = self.tab_list[0];
        } else {
            self.tab_size = 0;
        }
        Ok(())
    }

    /// Next tab column after `column` (0-based count of chars so far).
    /// Returns (column, last_tab). Mirrors get_next_tab_column.
    pub fn next_column(&self, column: u64, tab_index: &mut usize) -> (u64, bool) {
        if self.tab_size != 0 {
            return (
                column.wrapping_add(self.tab_size - column % self.tab_size),
                false,
            );
        }
        while *tab_index < self.tab_list.len() {
            let tab = self.tab_list[*tab_index];
            if column < tab {
                return (tab, false);
            }
            *tab_index += 1;
        }
        if self.extend_size != 0 {
            return (
                column.wrapping_add(self.extend_size - column % self.extend_size),
                false,
            );
        }
        if self.increment_size != 0 {
            let end_tab = self.tab_list[self.tab_list.len() - 1];
            return (
                column.wrapping_add(
                    self.increment_size
                        .wrapping_sub(column.wrapping_sub(end_tab) % self.increment_size),
                ),
                false,
            );
        }
        (0, true)
    }
}

/// Expand tabs to spaces. `initial_only` = -i (only convert tabs before
/// the first non-blank on each line).
pub fn expand(data: &[u8], stops: &TabStops, initial_only: bool) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(data.len() + 64);
    let mut i = 0usize;
    while i < data.len() {
        // per-line state
        let mut convert = true;
        let mut column: u64 = 0;
        let mut tab_index: usize = 0;
        while i < data.len() {
            let c = data[i];
            i += 1;
            let mut ch = c;
            if convert {
                if c == b'\t' {
                    let (mut next_tab_column, last_tab) = stops.next_column(column, &mut tab_index);
                    if last_tab {
                        next_tab_column = column.wrapping_add(1);
                    }
                    if next_tab_column < column {
                        return Err("input line is too long".into());
                    }
                    while {
                        column = column.wrapping_add(1);
                        column < next_tab_column
                    } {
                        out.push(b' ');
                    }
                    ch = b' ';
                } else if c == 0x08 {
                    column = column.saturating_sub(1);
                    tab_index = tab_index.saturating_sub(1);
                } else {
                    column = column.wrapping_add(1);
                    if column == 0 {
                        return Err("input line is too long".into());
                    }
                }
                convert &= !initial_only || ch == b' ' || ch == b'\t';
            }
            out.push(ch);
            if ch == b'\n' {
                break;
            }
        }
        // EOF mid-line just ends
    }
    Ok(out)
}
