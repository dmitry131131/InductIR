use anyhow::{Result, bail, ensure};
use std::fmt::{self, Display, Formatter};
use std::iter::Peekable;
use std::str::Chars;

#[derive(Clone, Debug)]
pub(super) enum Expr {
    Atom(String),
    List(Vec<Expr>),
}

impl Expr {
    pub fn atom(&self) -> Result<&str> {
        match self {
            Self::Atom(value) => Ok(value),
            Self::List(_) => bail!("Expected an atom, found {self}"),
        }
    }

    pub fn list(&self) -> Result<&[Expr]> {
        match self {
            Self::List(items) => Ok(items),
            Self::Atom(_) => bail!("Expected a list, found {self}"),
        }
    }
}

impl Display for Expr {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Atom(value) => out.write_str(value),
            Self::List(items) => {
                out.write_str("(")?;

                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.write_str(" ")?;
                    }

                    write!(out, "{item}")?;
                }

                out.write_str(")")
            }
        }
    }
}

pub(super) fn parse(text: &str) -> Result<Vec<Expr>> {
    ensure!(text.len() <= 2 * 1024 * 1024, "SMT input exceeds 2 MiB");
    group(&mut text.chars().peekable(), 0)
}

fn group(chars: &mut Peekable<Chars<'_>>, depth: usize) -> Result<Vec<Expr>> {
    ensure!(depth <= 128, "SMT expression nested too deeply");
    let mut items = Vec::new();

    while let Some(c) = chars.next() {
        match c {
            '(' => items.push(Expr::List(group(chars, depth + 1)?)),
            ')' if depth > 0 => return Ok(items),
            ')' => bail!("Unexpected closing parenthesis"),
            ';' => {
                chars.by_ref().take_while(|&ch| ch != '\n').for_each(drop);
            }
            '"' | '|' => {
                let mut token = String::from(c);

                loop {
                    let ch = chars
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("Unterminated quoted token"))?;

                    ensure!(ch != '\\', "Backslashes in quoted tokens are unsupported");
                    token.push(ch);

                    if ch == c {
                        if c == '"' && chars.next_if_eq(&'"').is_some() {
                            token.push('"');
                        } else {
                            break;
                        }
                    }
                }

                items.push(Expr::Atom(token));
            }
            c if c.is_ascii_whitespace() => {}
            _ => {
                let mut token = String::from(c);

                while let Some(ch) =
                    chars.next_if(|&ch| !ch.is_ascii_whitespace() && !"();|\"".contains(ch))
                {
                    token.push(ch);
                }

                items.push(Expr::Atom(token));
            }
        }
    }

    ensure!(depth == 0, "Unclosed list");
    Ok(items)
}
