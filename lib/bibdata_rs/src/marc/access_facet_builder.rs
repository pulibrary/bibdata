use std::sync::LazyLock;

use figgy_marc::FiggyMmsIdCache;
use itertools::Itertools;
use marctk::{Field, Record};
use serde_json::{Value, json};

use crate::marc::{
    electronic_portfolio::electronic_portfolio_s, figgy::figgy_1display,
    holdings::holding_location::location_codes, record_facet_mapping::formats,
    utils::display_format::display_format,
};

pub fn build(record: &Record, cache: Option<&LazyLock<FiggyMmsIdCache>>) -> Vec<String> {
    let mut access_facets = vec![
        electronic_portfolio(record),
        in_library(record),
        marc_indicator(record),
        digitized_in_figgy(record, cache),
    ]
    .into_iter()
    .flatten()
    .collect_vec();

    access_facets.sort_unstable();
    access_facets.dedup();

    access_facets
}

fn electronic_portfolio(record: &Record) -> Option<String> {
    match electronic_portfolio_s(record).len() {
        1.. => Some("Online".to_string()),
        0 => None,
    }
}

fn in_library(record: &Record) -> Option<String> {
    match location_codes(&record).len() {
        1.. => Some("In the Library".to_string()),
        0 => None,
    }
}

fn digitized_in_figgy(
    record: &Record,
    cache: Option<&LazyLock<FiggyMmsIdCache>>,
) -> Option<String> {
    match figgy_1display(&record, cache, |figgy_items, record| {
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
        None => None,
    }
}

fn marc_indicator(record: &Record) -> Option<String> {
    match record.extract_fields("856").next() {
        Some(field) => marc_indicator_value(field),
        None => None,
    }
}

fn marc_indicator_value(field: &Field) -> Option<String> {
    match field.ind2() {
        "0" | "1" | " " => Some("Online".to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    static SMALL_CACHE: LazyLock<FiggyMmsIdCache> = LazyLock::new(|| {
        HashMap::from([
            (
                String::from("9965054633506421"),
                vec![
                    json!({"ark":"http://arks.princeton.edu/ark:/88435/dc08613099f","iiif_manifest_url":"https://figgy.princeton.edu/concern/scanned_resources/4abf0d8c-a64a-4422-a3f4-229fd9b3b28d/manifest","label":{"@value":"Stress Analysis of Coil Support Frames for B-3 Machine.","@language":"en"},"portion_note":null,"visibility":{"value":"open","label":"open","definition":"Open to the world. Anyone can view."}}),
                ],
            ),
            (
                String::from("99100829483506421"),
                vec![
                    json!({"ark":"http://arks.princeton.edu/ark:/88435/dc5425km496","iiif_manifest_url":"https://figgy.princeton.edu/concern/scanned_resources/f4930df2-d7be-4997-87fd-ac429a23084a/manifest","label":{"@value":"Самые большие / С. Федорченко ; рисунки Ю Пименова.","@language":"ru"},"portion_note":null,"visibility":{"value":"open","label":"open","definition":"Open to the world. Anyone can view."}}),
                ],
            ),
        ])
    });

    #[test]
    fn it_calculates_the_correct_value() {
        let record =
            Record::from_breaker("=LDR 02190cdm a2200385 i 4500
=001 9965054633506421
=008 911219d19912007ohufr-p-------0---a0eng-c
=260 \\ $aCincinnati, Ohio : $bAmerican Drama Institute,$cc1991-
=852 0\\$bmarquand$cstacks$hND1053.4$i.K5 1934$822617214130006421
=852 0\\$beastasian$cpl$hND1053.4$i.K5 1934$822966900120006421
=856 \\1$aconnell
=951 \\\\$aAvailable$kAvailable from 1869 volume: 1 issue: 1.$w2021-07-13 12:24:58$853443322630006421$xhttps://example.com$iSome Note
=953 \\\\$a53443322630006421$b1990
=954 \\\\$a53443322630006421
=951 \\\\$aAvailable$kAvailable from 01/04/1990. Most recent 1 year(s) not available.$nProQuest Central$853443322640006421$xhttps://na07.alma.exlibrisgroup.com/view/uresolver/01PRI_INST/openurl?u.ignore_date_coverage=true&amp;portfolio_pid=53443322640006421&amp;Force_direct=true
=953 \\\\$a53443322640006421$b1990
=954 \\\\$a53443322640006421")
                .unwrap();

        assert_eq!(
            build(&record, Some(&SMALL_CACHE)),
            vec!["In the Library".to_string(), "Online".to_string()]
        )
    }

    #[test]
    fn it_calculates_the_correct_value_from_location_codes() {
        let record =
            Record::from_breaker("=LDR 02646nas a2200673 i 4500
=001 99122306151806421
=951 \\\\$aAvailable$kAvailable from 1869 volume: 1 issue: 1.$w2021-07-13 12:24:58$853443322630006421$xhttps://example.com$iSome Note
=953 \\\\$a53443322630006421$b1990
=954 \\\\$a53443322630006421
=951 \\\\$aAvailable$kAvailable from 01/04/1990. Most recent 1 year(s) not available.$nProQuest Central$853443322640006421$xhttps://na07.alma.exlibrisgroup.com/view/uresolver/01PRI_INST/openurl?u.ignore_date_coverage=true&amp;portfolio_pid=53443322640006421&amp;Force_direct=true
=953 \\\\$a53443322640006421$b1990
=954 \\\\$a53443322640006421")
            .unwrap();

        assert_eq!(
            build(&record, Some(&SMALL_CACHE)),
            vec!["Online".to_string()]
        )
    }

    #[test]
    fn it_calculates_the_correct_value_from_electronic_portfolio() {
        let record = Record::from_breaker(
            "=LDR 02646nas a2200673 i 4500
=001 99122306151806421
=852 0\\$bmarquand$cstacks$hND1053.4$i.K5 1934$822617214130006421
=852 0\\$beastasian$cpl$hND1053.4$i.K5 1934$822966900120006421",
        )
        .unwrap();

        assert_eq!(
            build(&record, Some(&SMALL_CACHE)),
            vec!["In the Library".to_string()]
        )
    }

    #[test]
    fn it_calculates_the_correct_value_from_figgy_1display() {
        let record = Record::from_breaker(
            "=LDR 02190cdm a2200385 i 4500
=001 9965054633506421
=008 911219d19912007ohufr-p-------0---a0eng-c
=260 \\ $aCincinnati, Ohio : $bAmerican Drama Institute,$cc1991-",
        )
        .unwrap();

        assert_eq!(
            build(&record, Some(&SMALL_CACHE)),
            vec!["Online".to_string()]
        )
    }

    #[test]
    fn it_calculates_the_correct_value_from_marc_indicator() {
        let record = Record::from_breaker(
            "=LDR 02190cdm a2200385 i 4500
=856 \\1$aconnell",
        )
        .unwrap();

        assert_eq!(
            build(&record, Some(&SMALL_CACHE)),
            vec!["Online".to_string()]
        )
    }
}
