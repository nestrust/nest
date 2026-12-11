const IRREGULAR: &[(&str, &str)] = &[
    ("child", "children"),
    ("person", "people"),
    ("man", "men"),
    ("woman", "women"),
    ("mouse", "mice"),
    ("goose", "geese"),
];

pub fn singular(input: &str) -> String {
    inflect(input, singular_word)
}

pub fn plural(input: &str) -> String {
    inflect(input, plural_word)
}

fn inflect(input: &str, inflector: fn(&str) -> String) -> String {
    let Some((start, end)) = last_word_bounds(input) else {
        return input.to_string();
    };
    let word = &input[start..end];
    let inflected = apply_case(word, &inflector(&word.to_lowercase()));
    let mut output = String::with_capacity(input.len() + inflected.len());
    output.push_str(&input[..start]);
    output.push_str(&inflected);
    output.push_str(&input[end..]);
    output
}

fn singular_word(word: &str) -> String {
    if let Some((singular, _)) = IRREGULAR.iter().find(|(_, plural)| *plural == word) {
        return (*singular).to_string();
    }
    if let Some(stem) = word.strip_suffix("ies") {
        return format!("{stem}y");
    }
    if let Some(stem) = word.strip_suffix("ves") {
        if stem.ends_with('i') {
            return format!("{stem}fe");
        }
        return format!("{stem}f");
    }
    if word.ends_with("sses")
        || word.ends_with("xes")
        || word.ends_with("zes")
        || word.ends_with("ches")
        || word.ends_with("shes")
    {
        return word.trim_end_matches("es").to_string();
    }
    if word.ends_with('s') && !word.ends_with("ss") && word.len() > 1 {
        return word.trim_end_matches('s').to_string();
    }
    word.to_string()
}

fn plural_word(word: &str) -> String {
    if let Some((_, plural)) = IRREGULAR.iter().find(|(singular, _)| *singular == word) {
        return (*plural).to_string();
    }
    if word.ends_with('y') && is_consonant_before_suffix(word, 1) {
        return format!("{}ies", &word[..word.len() - 1]);
    }
    if word.ends_with('f') {
        return format!("{}ves", &word[..word.len() - 1]);
    }
    if word.ends_with("fe") {
        return format!("{}ves", &word[..word.len() - 2]);
    }
    if word.ends_with('s')
        || word.ends_with('x')
        || word.ends_with('z')
        || word.ends_with("ch")
        || word.ends_with("sh")
    {
        return format!("{word}es");
    }
    format!("{word}s")
}

fn last_word_bounds(input: &str) -> Option<(usize, usize)> {
    let mut end = None;
    for (index, char) in input.char_indices().rev() {
        if char.is_alphabetic() {
            end = Some(index + char.len_utf8());
            break;
        }
    }
    let end = end?;
    let mut run_start = 0;
    for (index, char) in input[..end].char_indices().rev() {
        if !char.is_alphabetic() {
            run_start = index + char.len_utf8();
            break;
        }
    }
    let run = &input[run_start..end];
    let mut boundary = run_start;
    let chars = run.char_indices().collect::<Vec<_>>();
    for window in chars.windows(2) {
        let (left_index, left) = window[0];
        let (right_index, right) = window[1];
        if right.is_uppercase() && left.is_lowercase() {
            boundary = run_start + right_index;
        } else if left.is_uppercase()
            && right.is_uppercase()
            && next_char_is_lowercase(run, left_index + left.len_utf8() + right.len_utf8())
        {
            boundary = run_start + right_index;
        }
    }
    Some((boundary, end))
}

fn next_char_is_lowercase(input: &str, index: usize) -> bool {
    input
        .get(index..)
        .and_then(|rest| rest.chars().next())
        .is_some_and(char::is_lowercase)
}

fn apply_case(original: &str, replacement: &str) -> String {
    if original.chars().all(|char| !char.is_lowercase()) {
        replacement.to_uppercase()
    } else if original.chars().next().is_some_and(char::is_uppercase)
        && original.chars().skip(1).all(|char| !char.is_uppercase())
    {
        capitalize(replacement)
    } else {
        replacement.to_string()
    }
}

fn capitalize(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn is_consonant_before_suffix(word: &str, suffix_chars: usize) -> bool {
    word.chars()
        .rev()
        .nth(suffix_chars)
        .is_some_and(|char| !matches!(char, 'a' | 'e' | 'i' | 'o' | 'u'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn singularizes_common_irregulars() {
        assert_eq!(singular("children"), "child");
        assert_eq!(singular("People"), "Person");
        assert_eq!(singular("MICE"), "MOUSE");
        assert_eq!(singular("geese"), "goose");
    }

    #[test]
    fn pluralizes_common_irregulars() {
        assert_eq!(plural("child"), "children");
        assert_eq!(plural("Person"), "People");
        assert_eq!(plural("MOUSE"), "MICE");
        assert_eq!(plural("goose"), "geese");
    }

    #[test]
    fn handles_regular_suffixes() {
        assert_eq!(singular("stories"), "story");
        assert_eq!(singular("wolves"), "wolf");
        assert_eq!(singular("classes"), "class");
        assert_eq!(singular("users"), "user");
        assert_eq!(singular("houses"), "house");
        assert_eq!(singular("glass"), "glass");
        assert_eq!(plural("story"), "stories");
        assert_eq!(plural("wolf"), "wolves");
        assert_eq!(plural("class"), "classes");
    }

    #[test]
    fn preserves_compound_shape() {
        assert_eq!(singular("UserProfiles"), "UserProfile");
        assert_eq!(singular("userProfiles"), "userProfile");
        assert_eq!(singular("user-profiles"), "user-profile");
        assert_eq!(plural("userProfile"), "userProfiles");
    }
}
