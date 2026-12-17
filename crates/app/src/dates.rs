//! Utilidades de fecha en horario local.

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};

pub const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

pub const WEEKDAYS: [&str; 7] = [
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
    "domingo",
];

/// Inicio (00:00) del día local que contiene `millis`.
pub fn start_of_day(millis: i64) -> i64 {
    let date = Local
        .timestamp_millis_opt(millis)
        .single()
        .map_or_else(|| Local::now().date_naive(), |dt| dt.date_naive());
    local_day_start(date)
}

/// Medianoche local de una fecha, en epoch millis.
pub fn local_day_start(date: NaiveDate) -> i64 {
    let naive = date.and_hms_opt(0, 0, 0).expect("00:00 es una hora válida");
    Local.from_local_datetime(&naive).earliest().map_or_else(
        || Local::now().timestamp_millis(),
        |dt| dt.timestamp_millis(),
    )
}

/// Días desde el 1/1/1970 de una fecha (para transportarla por la UI, donde
/// no hay enteros de 64 bits).
pub fn epoch_day(date: NaiveDate) -> i32 {
    let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).expect("1970-01-01 es válida");
    (date - epoch).num_days() as i32
}

pub fn date_from_epoch_day(day: i32) -> NaiveDate {
    let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).expect("1970-01-01 es válida");
    epoch + Duration::days(i64::from(day))
}

/// "Diciembre 2026"
pub fn month_label(year: i32, month: u32) -> String {
    format!("{} {year}", capitalize(MONTHS[(month - 1) as usize]))
}

/// "Jueves 17 de diciembre"
pub fn date_label(day_start_millis: i64) -> String {
    let dt = Local
        .timestamp_millis_opt(day_start_millis)
        .single()
        .unwrap_or_else(Local::now);
    let weekday = WEEKDAYS[dt.weekday().num_days_from_monday() as usize];
    format!(
        "{} {} de {}",
        capitalize(weekday),
        dt.day(),
        MONTHS[(dt.month() - 1) as usize]
    )
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_in_spanish() {
        assert_eq!(month_label(2026, 12), "Diciembre 2026");
        let date = NaiveDate::from_ymd_opt(2026, 12, 17).expect("fecha");
        assert_eq!(date_label(local_day_start(date)), "Jueves 17 de diciembre");
    }

    #[test]
    fn epoch_day_roundtrip() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 17).expect("fecha");
        assert_eq!(date_from_epoch_day(epoch_day(date)), date);
        assert_eq!(epoch_day(date), 20_804);
    }
}
