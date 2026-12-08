use itertools::Itertools;
use marctk::Record;

use crate::{
    languages::{language_name_owned, macrolanguage_codes},
    marc::fixed_field::general_information::slice_from_008,
};

pub fn language_name_display(record: &Record) -> Vec<String> {
    let codes = specific_codes(record);
    codes
        .clone()
        .into_iter()
        .unique()
        .filter(|code| !includes_more_specific_version(codes.clone(), code))
        .filter_map(|code| language_name_owned(code.to_string()))
        .collect_vec()
}

fn specific_codes(record: &Record) -> Vec<String> {
    let iso_codes = iso_041_fields(record);
    let all_codes = record.extract_values("041ad");
    let codes = if !iso_codes.is_empty() {
        iso_codes
    } else if !all_codes.is_empty() {
        all_codes
    } else {
        vec![]
    };
    codes
        .into_iter()
        .chain(slice_from_008(record, 35..38))
        .map(str::trim)
        .unique()
        .map(ToOwned::to_owned)
        .collect::<Vec<String>>()
}

fn iso_041_fields(record: &Record) -> Vec<&str> {
    record
        .extract_fields("041")
        .filter(|field| {
            field
                .get_subfields("2")
                .iter()
                .any(|subfield| subfield.content() == "iso639-3")
        })
        .flat_map(|field| {
            field
                .get_subfields("a")
                .into_iter()
                .chain(field.get_subfields("d"))
        })
        .map(|subfield| subfield.content())
        .collect_vec()
}

fn includes_more_specific_version(codes: Vec<String>, code_to_check: &str) -> bool {
    codes
        .iter()
        .any(|individual| macrolanguage_codes(individual).contains(&code_to_check))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_uses_041_iso_639_if_available() {
        let record = Record::from_breaker(
            r"=008 120627s2012    ncuabg  ob    001 0 eng d
=041 07 $abco$2iso639-3",
        )
        .unwrap();

        assert_eq!(
            language_name_display(&record),
            vec!["Kaluli".to_string(), "English".to_string()]
        );
    }

    #[test]
    fn it_prefers_041_iso_639_over_other_041_fields_if_available() {
        let record = Record::from_breaker(
            r"=008 220216s2020    mx a     b    000 0bspa  
=041 0\ $aspa$amyn
=041 07 $aspa$akek$2iso639-3",
        )
        .unwrap();

        assert_eq!(
            language_name_display(&record),
            vec!["Spanish".to_string(), "Kekchí".to_string()]
        )
    }

    #[test]
    fn it_prefers_the_individual_code_over_the_microlanguage_code() {
        let record = Record::from_breaker(
            r"=008 000310s1859    cc            000 0 chi d
=041 17 $awuu$heng$2iso639-3",
        )
        .unwrap();

        assert_eq!(
            language_name_display(&record),
            vec!["Wu Chinese".to_string()]
        )
    }
}
