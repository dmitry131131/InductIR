// LLVM prints a single function header line. Quoted type names may also contain '@'.
pub(super) fn function_name(header: &str) -> Option<&str> {
    let mut quoted = false;

    for (index, ch) in header.match_indices(['"', '@']) {
        if ch == "\"" {
            quoted = !quoted;
        } else if !quoted {
            let name = &header[index + 1..];

            if let Some(inner) = name.strip_prefix('"') {
                return Some(&name[..inner.find('"')? + 2]);
            }

            return name.split_once('(').map(|(name, _)| name);
        }
    }

    None
}

/// Extract named definitions from the assembly listing emitted by LLVM.
pub fn function_definitions(ir: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut lines = ir.split_inclusive('\n');
    let mut offset = 0;

    std::iter::from_fn(move || {
        while let Some(header) = lines.next() {
            let start = offset;
            offset += header.len();
            let header = header.trim();

            if !header.starts_with("define ") {
                continue;
            }

            let Some(name) = function_name(header) else {
                continue;
            };

            if !header.ends_with('}') {
                for line in lines.by_ref() {
                    offset += line.len();

                    if line.trim_start().strip_prefix('}').is_some_and(|tail| {
                        let tail = tail.trim();
                        tail.is_empty() || tail.starts_with(';')
                    }) {
                        break;
                    }
                }
            }

            return Some((name, &ir[start..offset]));
        }

        None
    })
}
