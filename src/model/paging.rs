//! Pagination: page arithmetic for a fixed-size list.

use std::ops::Range;

/// Entries per page.
pub const PER_PAGE: usize = 10;

/// Tracks the current page of a fixed-size list.
#[derive(Debug, Clone, Copy)]
pub struct Pager {
    per_page: usize,
    total: usize,
    page: usize,
}

impl Pager {
    /// A pager over `total` items, `per_page` at a time, starting on page 0.
    pub const fn new(per_page: usize, total: usize) -> Self {
        assert!(per_page > 0, "per_page must be greater than zero");
        Self {
            per_page,
            total,
            page: 0,
        }
    }

    /// Zero-based current page.
    pub const fn page(&self) -> usize {
        self.page
    }

    /// Number of pages.
    pub const fn count(&self) -> usize {
        self.total.div_ceil(self.per_page)
    }

    /// Whether there is a page before the current one.
    pub const fn has_prev(&self) -> bool {
        self.page > 0
    }

    /// Whether there is a page after the current one.
    pub const fn has_next(&self) -> bool {
        self.page.saturating_add(1) < self.count()
    }

    /// Index range of the items on `page`.
    pub fn range_for(&self, page: usize) -> Range<usize> {
        let start = page.saturating_mul(self.per_page).min(self.total);
        let end = start.saturating_add(self.per_page).min(self.total);
        start..end
    }

    /// Moves to `page`. Returns `false` (and does nothing) if it is out of
    /// range or already current.
    pub const fn go(&mut self, page: usize) -> bool {
        if page == self.page || page >= self.count() {
            return false;
        }
        self.page = page;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_items_make_two_pages() {
        let p = Pager::new(10, 12);
        assert_eq!(p.count(), 2);
        assert_eq!(p.range_for(0), 0..10);
    }

    #[test]
    fn last_page_is_short() {
        let mut p = Pager::new(10, 12);
        assert!(p.go(1));
        assert_eq!(p.range_for(1), 10..12);
        assert!(p.has_prev());
        assert!(!p.has_next());
    }

    #[test]
    fn go_rejects_invalid_moves() {
        let mut p = Pager::new(10, 12);
        assert!(!p.go(0), "already there");
        assert!(!p.go(2), "out of range");
        assert_eq!(p.page(), 0);
    }

    #[test]
    #[should_panic(expected = "per_page must be greater than zero")]
    fn zero_page_size_is_rejected() {
        let _ = Pager::new(0, 12);
    }

    #[test]
    fn huge_page_index_saturates_safely() {
        let p = Pager::new(10, 12);
        assert_eq!(p.range_for(usize::MAX), 12..12);
    }

    #[test]
    fn empty_list_has_no_pages() {
        let p = Pager::new(10, 0);
        assert_eq!(p.count(), 0);
        assert_eq!(p.range_for(0), 0..0);
        assert!(!p.has_next());
    }
}
