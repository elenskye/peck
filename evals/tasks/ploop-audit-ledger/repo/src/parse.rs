use crate::bill::Bill;

/// 金额「12.34」「8」→ 分。
pub fn parse_amount(s: &str) -> Option<i64> {
    let s = s.trim();
    let (yuan, fen) = s.split_once('.').unwrap_or((s, "0"));
    if fen.len() > 2 {
        return None;
    }
    Some(yuan.parse::<i64>().ok()? * 100 + fen.parse::<i64>().ok()?)
}

/// 一行「日期,分类,金额」→ 账单；空行、`#` 开头的跳过，写错的报第几行。
pub fn parse_lines(text: &str) -> Result<Vec<Bill>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(',').map(str::trim).collect();
        let [date, category, amount] = parts[..] else {
            return Err(format!("第 {} 行要三列", i + 1));
        };
        let cents = parse_amount(amount).ok_or_else(|| format!("第 {} 行金额不对：{amount}", i + 1))?;
        out.push(Bill { date: date.to_string(), category: category.to_string(), cents });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts() {
        assert_eq!(parse_amount("12.34"), Some(1234));
        assert_eq!(parse_amount("8"), Some(800));
        assert_eq!(parse_amount("1.234"), None);
    }

    #[test]
    fn lines() {
        let bills = parse_lines("# 账单\n2026-01-03, 餐饮, 23.50\n\n2026-01-04,交通,4").unwrap();
        assert_eq!(bills.len(), 2);
        assert_eq!(bills[1].cents, 400);
        assert!(parse_lines("2026-01-03,餐饮").is_err());
    }
}
