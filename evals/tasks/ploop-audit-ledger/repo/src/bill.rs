/// 一条账单：日期（YYYY-MM-DD）、分类、金额（分）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bill {
    pub date: String,
    pub category: String,
    pub cents: i64,
}

impl Bill {
    /// 这条账单的年月，`(2026, 3)`。
    pub fn year_month(&self) -> (u32, u32) {
        let mut it = self.date.split('-');
        let y = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let m = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        (y, m)
    }
}
