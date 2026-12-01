pub fn find_unsubstituted_license_parameter(mut contents: &str) -> Option<&str> {
    // slightly more complicated code than iterating over all forbidden strings
    // and doing str.contains() in order to not do 70 scans over the file.
    while let Some(begin_idx) = contents.find(|c| c == '<' || c == '[') {
        let potential_template = &contents[begin_idx..];
        let opening_char = potential_template.chars().next().unwrap();
        let closing_char = if opening_char == '<' { '>' } else { ']' };

        contents = &contents[begin_idx + 1..];

        if let Some(end_idx) = potential_template.find(closing_char) {
            let potential_parameter = &potential_template[..end_idx + 1];
            // fast path: do not check against list if this is a very long string
            if potential_parameter.len() > 100 {
                continue;
            }

            for forbidden in FORBIDDEN_STRINGS {
                if &potential_parameter[1..potential_parameter.len() - 1] == *forbidden {
                    return Some(potential_parameter);
                }
            }
        }
    }

    return None;

    // this list is extracted from https://github.com/spdx/license-list-data/tree/main/template
    // by searching for any `[` or `<` and manually filtering the results.
    const FORBIDDEN_STRINGS: &[&str] = &[
        "$date-of-document",
        "$date-of-software",
        "Asset Name",
        "Asset Owner",
        "AUTHOR",
        "author's name or designee",
        "COMPLETE THIS",
        "copyright holder",
        "COPYRIGHT HOLDER",
        "copyright holders",
        "COPYRIGHT HOLDERS",
        "Copyright Holder's name",
        "Copyright Information",
        "Copyright Inhaber",
        "copyright notice",
        "dates of first publication",
        "dates of first publication, as appearing in the Notice in the Original Code",
        "distinguishing full name of the released Open Data and its version number",
        "EMAIL",
        "Enter address above",
        "Enter full name of Initial Contributor",
        "Enter URL for Designated Web Site of Initial Contributor",
        "HOLDERS",
        "Insert Initial Contributor's Designated Web Site here",
        "insert standard reference number:publication year",
        "Insert the name of the Initial Contributor here",
        "insert your license name here",
        "Jahr",
        "jj",
        "NAME",
        "Name des Rechtsinhabers",
        "name of author",
        "name of copyright holder",
        "name of copyright owner",
        "Name of Development Group",
        "Name of Development Group, Name of Institution",
        "Name of Institution",
        "name of library",
        "name of library's interface",
        "name of library's license",
        "name of licensor",
        "name of software, version number, and release date",
        "one line to give the library's name and an idea of what it does.",
        "one line to give the program's name and a brief idea of what it does.",
        "one line to give the program's name and an idea of what it does.",
        "one or more legally recognised persons or entities offering the Work under the terms and conditions of this Licence",
        "ORGANIZATION",
        "owner",
        "OWNER",
        "Owner Organization",
        "Owner Organization Name",
        "PRODUCT",
        "program",
        "program/widget",
        "related entities",
        "Software Name",
        "SOFTWARE NAME",
        "STATE",
        "URL for Development Group/Institution",
        "various years",
        "xxxx",
        "year",
        "Year",
        "YEAR",
        "Year to be included",
        "yyyy",
        "yyyy, yyyy",
    ];
}

#[test]
fn test_this_repositories_license() {
    assert_eq!(
        find_unsubstituted_license_parameter(include_str!("../LICENSE")),
        Some("[yyyy]")
    );
}
