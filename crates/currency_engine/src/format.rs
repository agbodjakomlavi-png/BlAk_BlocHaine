use domain::{Currency, Money};
use rust_decimal::Decimal;

/// Locale-aware display helper (simplified). Full CLDR formatting is deferred.
/// Uses Decimal only — never f32/f64 for monetary representation.
pub fn format_money(money: &Money, currency: &Currency, locale: &str) -> String {
    let scale_factor = Decimal::new(1, money.scale as u32);
    let major = Decimal::from(money.amount_minor) * scale_factor;
    let symbol = currency.alphabetic_code.as_str();
    match locale {
        "fr" | "es" => format!("{major} {symbol}"),
        _ => format!("{symbol} {major}"),
    }
}
