use std::collections::BTreeMap;
use std::{env, fs, process::ExitCode};

fn settle(text: &str) -> Result<String, String> {
    let mut contract = None;
    let mut sales = BTreeMap::new();
    let mut returns = BTreeMap::new();
    let mut previous = None;
    let parse = |value: &str| {
        value
            .parse::<u64>()
            .map_err(|_| format!("invalid amount {value}"))
    };

    for line in text.lines().filter(|line| !line.is_empty()) {
        let fields: Vec<_> = line.split('\t').collect();
        match fields.as_slice() {
            ["contract", threshold, bps] if contract.is_none() => {
                contract = Some((parse(threshold)?, parse(bps)?));
            }
            ["previous", amount] if previous.is_none() => previous = Some(parse(amount)?),
            ["sale", id, amount] => {
                if sales.insert(*id, parse(amount)?).is_some() {
                    return Err(format!("duplicate sale {id}"));
                }
            }
            ["return", id, original, amount] => {
                let entry = (*original, parse(amount)?);
                if let Some(existing) = returns.insert(*id, entry) {
                    if existing != entry {
                        return Err(format!("conflicting return {id}"));
                    }
                }
            }
            _ => return Err(format!("invalid record {line}")),
        }
    }

    let (threshold, bps) = contract.ok_or("missing contract")?;
    if bps > 10_000 {
        return Err("rebate basis points must be at most 10000".to_owned());
    }
    let previous = previous.ok_or("missing previous settlement")?;
    for (id, (original, amount)) in returns {
        let remaining = sales
            .get_mut(original)
            .ok_or_else(|| format!("return {id} lacks original sale"))?;
        *remaining = remaining
            .checked_sub(amount)
            .ok_or_else(|| format!("return {id} exceeds original sale"))?;
    }
    let eligible: u128 = sales.values().map(|amount| u128::from(*amount)).sum();
    let due = if eligible >= u128::from(threshold) {
        (eligible * u128::from(bps) + 5000) / 10_000
    } else {
        0
    };
    let adjustment =
        i128::try_from(due).map_err(|_| "settlement too large")? - i128::from(previous);
    Ok(format!(
        "eligible_minor={eligible}\nrebate_minor={due}\nadjustment_minor={adjustment}"
    ))
}

fn main() -> ExitCode {
    let Some(path) = env::args_os().nth(1) else {
        eprintln!("usage: rebate-settlement-lab <case.tsv>");
        return ExitCode::from(2);
    };
    match fs::read_to_string(path)
        .map_err(|error| error.to_string())
        .and_then(|text| settle(&text))
    {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::settle;

    #[test]
    fn original_settlement_pays_two_percent() {
        assert_eq!(
            settle(include_str!("../fixtures/original.tsv")).unwrap(),
            "eligible_minor=10200000\nrebate_minor=204000\nadjustment_minor=204000"
        );
    }

    #[test]
    fn late_return_drops_below_threshold_and_reverses_the_full_rebate() {
        assert_eq!(
            settle(include_str!("../fixtures/late-return.tsv")).unwrap(),
            include_str!("../fixtures/expected.txt").trim_end()
        );
    }
}
