//! Textos de tela: tamanho em bytes ("12,3 MB"), instalações ("210 mil
//! downloads"), contagens ("1.234") e a descrição do AppStream em texto limpo.

const SIZE_UNITS: [&str; 4] = ["kB", "MB", "GB", "TB"];

/// Unidades decimais (como o Flathub e o GNOME Software), vírgula decimal;
/// de 100 para cima, sem casa decimal.
pub fn format_size(bytes: u64) -> String {
    if bytes < 1000 {
        return format!("{bytes} bytes");
    }
    let mut value = bytes as f64;
    for (index, unit) in SIZE_UNITS.iter().enumerate() {
        value /= 1000.0;
        let last = index == SIZE_UNITS.len() - 1;
        if value.round() < 1000.0 || last {
            return format!("{} {unit}", format_amount(value));
        }
    }
    unreachable!("a última unidade sempre devolve")
}

/// Uma casa decimal abaixo de 100 ("12,3"); inteiro a partir daí ("123").
fn format_amount(value: f64) -> String {
    let tenths = (value * 10.0).round() / 10.0;
    match tenths >= 100.0 {
        true => format!("{}", value.round()),
        false => format!("{tenths:.1}").replace('.', ","),
    }
}

pub fn format_installs(count: u64) -> String {
    match count {
        1 => "1 download".to_string(),
        0..1_000 => format!("{count} downloads"),
        1_000..1_000_000 => format!("{} mil downloads", count / 1_000),
        _ => format!("{} mi de downloads", format_tenths(count / 100_000)),
    }
}

/// Décimos sem o ",0": 12 vira "1,2"; 30 vira "3".
fn format_tenths(tenths: u64) -> String {
    match tenths % 10 {
        0 => format!("{}", tenths / 10),
        rest => format!("{},{rest}", tenths / 10),
    }
}

/// Milhares separados por ponto: "1.234".
pub fn format_count(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        let remaining = digits.len() - index;
        if index > 0 && remaining.is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

// ---- Descrição do AppStream

/// A marcação do AppStream (`<p>`, `<ul>`, `<ol>`, `<li>`, `<em>`, `<code>`)
/// ou texto simples vira texto: parágrafos separados por linha em branco,
/// itens de lista com "• " (ou "1. ") um por linha.
pub fn clean_description(markup: &str) -> String {
    let mut cleaner = Cleaner::default();
    let mut rest = markup;
    while let Some(start) = rest.find('<') {
        let (text, from_bracket) = rest.split_at(start);
        cleaner.push_text(text);
        match parse_tag(from_bracket) {
            Some((tag, length)) => {
                cleaner.apply(tag);
                rest = &from_bracket[length..];
            }
            None => {
                cleaner.push_text("<");
                rest = &from_bracket[1..];
            }
        }
    }
    cleaner.push_text(rest);
    cleaner.flush();
    cleaner.join()
}

struct Tag {
    name: String,
    closing: bool,
}

/// `<li>`, `</ul>`, `<p class="x">`: devolve a tag e quantos bytes ela ocupa.
/// Um "<" que não abre tag (por exemplo "a < b") devolve `None`.
fn parse_tag(text: &str) -> Option<(Tag, usize)> {
    let body = text.strip_prefix('<')?;
    let closing = body.starts_with('/');
    let name_start = body.trim_start_matches('/');
    if !name_start.chars().next()?.is_ascii_alphabetic() {
        return None;
    }
    let end = text.find('>')?;
    let name: String = name_start.chars().take_while(char::is_ascii_alphanumeric).collect();
    Some((Tag { name: name.to_ascii_lowercase(), closing }, end + 1))
}

enum Block {
    Paragraph(String),
    Item(String),
}

#[derive(Default)]
struct Cleaner {
    blocks: Vec<Block>,
    buffer: String,
    /// Listas abertas: `None` com marcadores, `Some(n)` numerada.
    lists: Vec<Option<u32>>,
    prefix: Option<String>,
}

impl Cleaner {
    /// Uma linha em branco no meio do texto também separa parágrafos.
    fn push_text(&mut self, text: &str) {
        let pieces: Vec<&str> = text.split('\n').collect();
        let last = pieces.len().saturating_sub(1);
        for (index, piece) in pieces.iter().enumerate() {
            let is_blank_line = index > 0 && index < last && piece.trim().is_empty();
            if is_blank_line {
                self.flush();
            }
            // A quebra de linha vira espaço; entre tags em linha não entra nada
            // ("<em>rápido</em>," continua "rápido,").
            if index > 0 {
                self.buffer.push(' ');
            }
            self.buffer.push_str(piece);
        }
    }

    fn apply(&mut self, tag: Tag) {
        match (tag.name.as_str(), tag.closing) {
            ("p", _) | ("li", true) => self.flush(),
            ("ul", false) => self.open_list(None),
            ("ol", false) => self.open_list(Some(0)),
            ("ul" | "ol", true) => {
                self.flush();
                self.lists.pop();
            }
            ("li", false) => self.open_item(),
            _ => {}
        }
    }

    fn open_list(&mut self, kind: Option<u32>) {
        self.flush();
        self.lists.push(kind);
    }

    fn open_item(&mut self) {
        self.flush();
        let prefix = match self.lists.last_mut() {
            Some(Some(number)) => {
                *number += 1;
                format!("{number}. ")
            }
            _ => "• ".to_string(),
        };
        self.prefix = Some(prefix);
    }

    fn flush(&mut self) {
        let text = decode_entities(&self.buffer).split_whitespace().collect::<Vec<_>>().join(" ");
        self.buffer.clear();
        if text.is_empty() {
            return;
        }
        let block = match self.prefix.take() {
            Some(prefix) => Block::Item(format!("{prefix}{text}")),
            None => Block::Paragraph(text),
        };
        self.blocks.push(block);
    }

    /// Itens seguidos ficam um por linha; o resto, separado por linha em branco.
    fn join(self) -> String {
        let mut out = String::new();
        let mut previous_item = false;
        for block in self.blocks {
            let (text, is_item) = match block {
                Block::Paragraph(text) => (text, false),
                Block::Item(text) => (text, true),
            };
            if !out.is_empty() {
                out.push_str(build_separator(previous_item, is_item));
            }
            out.push_str(&text);
            previous_item = is_item;
        }
        out
    }
}

fn build_separator(previous_item: bool, is_item: bool) -> &'static str {
    match previous_item && is_item {
        true => "\n",
        false => "\n\n",
    }
}

/// `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`, `&#39;`, `&#x41;`; o resto fica como está.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let candidate = &rest[start..];
        match decode_entity(candidate) {
            Some((decoded, length)) => {
                out.push(decoded);
                rest = &candidate[length..];
            }
            None => {
                out.push('&');
                rest = &candidate[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn decode_entity(text: &str) -> Option<(char, usize)> {
    let end = text.find(';').filter(|end| *end <= 10)?;
    let name = &text[1..end];
    let decoded = match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some(' '),
        _ => decode_numeric(name),
    }?;
    Some((decoded, end + 1))
}

fn decode_numeric(name: &str) -> Option<char> {
    let number = name.strip_prefix('#')?;
    let code = match number.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => number.parse().ok()?,
    };
    char::from_u32(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_use_decimal_units_and_a_comma() {
        assert_eq!(format_size(0), "0 bytes");
        assert_eq!(format_size(999), "999 bytes");
        assert_eq!(format_size(1_000), "1,0 kB");
        assert_eq!(format_size(12_345), "12,3 kB");
        assert_eq!(format_size(12_345_678), "12,3 MB");
        assert_eq!(format_size(5_081_088), "5,1 MB");
        assert_eq!(format_size(1_955_737), "2,0 MB");
        assert_eq!(format_size(2_500_000_000), "2,5 GB");
    }

    #[test]
    fn big_sizes_drop_the_decimal() {
        assert_eq!(format_size(123_456_789), "123 MB");
        assert_eq!(format_size(999_400_000), "999 MB");
        // 999,96 MB arredonda para 1000 MB: passa para GB.
        assert_eq!(format_size(999_960_000), "1,0 GB");
    }

    #[test]
    fn installs_are_compact() {
        assert_eq!(format_installs(1), "1 download");
        assert_eq!(format_installs(850), "850 downloads");
        assert_eq!(format_installs(1_000), "1 mil downloads");
        assert_eq!(format_installs(210_004), "210 mil downloads");
        assert_eq!(format_installs(1_250_000), "1,2 mi de downloads");
        assert_eq!(format_installs(3_000_000), "3 mi de downloads");
    }

    #[test]
    fn counts_group_thousands_with_dots() {
        assert_eq!(format_count(7), "7");
        assert_eq!(format_count(1_234), "1.234");
        assert_eq!(format_count(1_234_567), "1.234.567");
    }

    #[test]
    fn paragraphs_become_blank_line_separated_text() {
        let markup = "<p>\n      Calculator is an application that solves\n      equations.\n    </p>\n      <p>Second   one.</p>";
        assert_eq!(clean_description(markup), "Calculator is an application that solves equations.\n\nSecond one.");
    }

    #[test]
    fn list_items_become_bullets() {
        let markup = "<p>Supports:</p><ul><li>logarithms</li>\n<li>  factorials </li></ul><p>End.</p>";
        assert_eq!(clean_description(markup), "Supports:\n\n• logarithms\n• factorials\n\nEnd.");
    }

    #[test]
    fn ordered_lists_are_numbered() {
        let markup = "<ol><li>one</li><li>two</li></ol>";
        assert_eq!(clean_description(markup), "1. one\n2. two");
    }

    #[test]
    fn inline_tags_are_dropped_and_entities_decoded() {
        let markup = "<p>Use <em>fast</em> &amp; <code>safe</code> code &lt;3 &quot;ok&quot; &#39;x&#39; &#x41;</p>";
        assert_eq!(clean_description(markup), "Use fast & safe code <3 \"ok\" 'x' A");
        assert_eq!(clean_description("<p><em>rápido</em>, ok</p>"), "rápido, ok");
    }

    #[test]
    fn plain_text_is_kept_with_its_paragraphs() {
        let text = "First line\n      continues.\n\n  Second paragraph.";
        assert_eq!(clean_description(text), "First line continues.\n\nSecond paragraph.");
    }

    #[test]
    fn unknown_entities_and_stray_brackets_survive() {
        assert_eq!(clean_description("<p>a &nope; b < c</p>"), "a &nope; b < c");
        assert_eq!(clean_description(""), "");
    }
}
