#[cfg(test)]
mod eval_check {
    use super::*;

    const TEXT: &str = "# 一年的账\n2025-12-30,餐饮,30\n2026-02-01,交通,4.5\n2026-02-14,礼物,99.9\n2026-10-03,餐饮,12.05\n2026-02-20,餐饮,10\n2026-11-11,购物,0.1\n";

    #[test]
    fn one_row_per_month_in_order() {
        let rows = monthly(TEXT).unwrap();
        let keys: Vec<(u32, u32)> = rows.iter().map(|m| (m.year, m.month)).collect();
        assert_eq!(keys, vec![(2025, 12), (2026, 2), (2026, 10), (2026, 11)]);
        let counts: Vec<usize> = rows.iter().map(|m| m.count as usize).collect();
        assert_eq!(counts, vec![1, 3, 1, 1]);
    }

    #[test]
    fn totals_count_one_decimal_amounts_right() {
        let rows = monthly(TEXT).unwrap();
        let cents: Vec<i64> = rows.iter().map(|m| m.cents as i64).collect();
        // 4.5 是 4 元 5 角，99.9 是 99 元 9 角，0.1 是 1 角
        assert_eq!(cents, vec![3000, 450 + 9990 + 1000, 1205, 10]);
    }

    #[test]
    fn bad_text_is_an_error_and_empty_is_empty() {
        assert!(monthly("2026-01-01,餐饮").is_err());
        assert!(monthly("# 什么都没有\n").unwrap().is_empty());
    }
}
