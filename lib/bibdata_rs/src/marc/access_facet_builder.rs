use marctk::{Field, Record};
use serde_json::{Value, json};

use crate::marc::{electronic_portfolio::electronic_portfolio_s, figgy::figgy_1display, holdings::holding_location::location_codes, record_facet_mapping::formats, utils::display_format::display_format};

pub fn build(record: &Record) -> Vec<Option<String>> {
    let mut access_facets = vec![
        electronic_portfolio(record),
        in_library(record),
        marc_indicator(record),
        digitized_in_figgy(record)
    ];
    access_facets.sort_unstable();
    access_facets.dedup();
    access_facets.shrink_to_fit();

    access_facets
}

fn electronic_portfolio(record: &Record) -> Option<String> {
    match electronic_portfolio_s(record).len() {
        1.. => Some("Online".to_string()),
        0 => None
    }
}

fn in_library(record: &Record) -> Option<String> {
    match location_codes(&record).len() {
        1.. => Some("In the Library".to_string()),
        0 => None
    }
}

fn digitized_in_figgy(record: &Record) -> Option<String> {
    match figgy_1display(&record, None, |figgy_items, record| {
        figgy_items
            .iter()
            .map(|figgy_item| {
                let mut item = figgy_item.as_object().unwrap().clone();
                let format = display_format(formats(record));
                let source_id = record.get_control_fields("001").first().unwrap().content();
                item.insert("display_format".to_owned(), json!(format));
                item.insert("source_id".to_owned(), json!(source_id));
                serde_json::to_value(item).unwrap()
            })
            .collect::<Vec<Value>>()
    }) {
        Some(_value) => Some("Online".to_string()),
        None => None
    }
}

fn marc_indicator(record: &Record) -> Option<String> {
    match record.extract_fields("856")
        .next() {
            Some(field) => marc_indicator_value(field),
            None => None
        }
}

fn marc_indicator_value(field: &Field) -> Option<String> {
    match field.ind2() {
        "0" | "1" | " " => Some("Online".to_string()),
        _ => None
    }
}
