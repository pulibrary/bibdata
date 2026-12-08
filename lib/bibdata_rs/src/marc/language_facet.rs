use itertools::Itertools;
use marctk::Record;

use crate::{
    languages::language_name_owned,
    marc::{indigenous_languages::in_an_indigenous_language, language::language_codes},
};

pub fn language_facet(record: &Record) -> Vec<String> {
    let mut languages = marc_languages(record);
    if in_an_indigenous_language(record) {
        languages.push("Indigenous Languages (Western Hemisphere)".to_string());
    }

    languages
}

fn marc_languages(record: &Record) -> Vec<String> {
    language_codes(record)
        .filter_map(|code| language_name_owned(code.to_string()))
        .collect_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_can_get_language_from_control_field() {
        let record =
            Record::from_breaker(r"=008 911219d19912007ohufr-p-------0---a0eng-c").unwrap();
        assert_eq!(marc_languages(&record), vec!["English".to_string()])
    }

    #[test]
    fn it_can_get_language_from_041_fields() {
        let record = Record::from_breaker(
            r"=008 911219d19912007ohufr-p-------0---a0eng-c
=041 0\ $aspa$amyn
=041 07 $aspa$akek$2iso639-3",
        )
        .unwrap();
        assert_eq!(
            marc_languages(&record),
            vec![
                "Spanish".to_string(),
                "Mayan languages".to_string(),
                "Kekchí".to_string(),
                "English".to_string()
            ]
        )
    }

    #[test]
    fn it_can_identify_and_add_indigenous_language() {
        let record = Record::from_breaker(
            r"=008 911219d19912007ohufr-p-------0---a0eng-c
=041 0\ $aspa$amyn
=041 07 $aspa$akek$2iso639-3
=650 \0 $aMunsee language $vTexts.",
        )
        .unwrap();
        assert!(in_an_indigenous_language(&record));
        assert_eq!(
            language_facet(&record),
            vec![
                "Spanish".to_string(),
                "Mayan languages".to_string(),
                "Kekchí".to_string(),
                "English".to_string(),
                "Indigenous Languages (Western Hemisphere)".to_string()
            ]
        )
    }
}
