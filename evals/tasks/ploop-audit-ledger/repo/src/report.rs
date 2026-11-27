use crate::bill::Bill;

/// 某个分类的总额（分）。
pub fn total_for(bills: &[Bill], category: &str) -> i64 {
    bills.iter().filter(|b| b.category == category).map(|b| b.cents).sum()
}

/// 金额显示成「12.34」。
pub fn yuan(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}", cents.abs() / 100, cents.abs() % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bill(date: &str, category: &str, cents: i64) -> Bill {
        Bill { date: date.into(), category: category.into(), cents }
    }

    #[test]
    fn totals_and_display() {
        let bills = [bill("2026-01-03", "餐饮", 2350), bill("2026-01-04", "交通", 400), bill("2026-01-09", "餐饮", 1200)];
        assert_eq!(total_for(&bills, "餐饮"), 3550);
        assert_eq!(yuan(3550), "35.50");
        assert_eq!(yuan(-5), "-0.05");
    }
}
