//! Where spaces go on a line.

use isimud_lexer::{Level, Token, TokenKind};

use crate::Kind;

/// What a token wants on one of its sides.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Side {
    /// Nothing, whatever the other token wants.
    Tight,
    /// What the author wrote.
    Kept,
    /// A space, unless the other token is against it.
    #[default]
    Free,
}

#[derive(Clone, Copy, Default)]
pub struct Spacing {
    pub before: Side,
    pub after: Side,
    /// Whether this ends `i++` or `i--`.
    pub is_postfix: bool,
}

impl Spacing {
    /// Whether a space goes between this and what wants `next` before it.
    pub fn space_before(self, next: Side, had_space: bool) -> bool {
        match (self.after, next) {
            (Side::Tight, _) | (_, Side::Tight) => false,
            (Side::Kept, _) | (_, Side::Kept) => had_space,
            (Side::Free, Side::Free) => true,
        }
    }
}

fn sides(before: Side, after: Side) -> Spacing {
    Spacing {
        before,
        after,
        is_postfix: false,
    }
}

/// Whether two tokens have nothing between them.
pub fn touch(pair: &[Token]) -> bool {
    pair[0].span.end == pair[1].span.start
}

/// Whether two tokens are a single operator if nothing is between them.
pub fn is_one_operator(pair: &[Token], level: Level) -> bool {
    are_one_operator(&pair[0].kind, &pair[1].kind, level)
}

fn are_one_operator(first: &TokenKind, second: &TokenKind, level: Level) -> bool {
    match (first, second) {
        (TokenKind::Lt, TokenKind::Lt | TokenKind::LtEq)
        | (TokenKind::Gt, TokenKind::Gt | TokenKind::GtEq) => true,
        // At the low level, it follows two pointers.
        (TokenKind::Star, TokenKind::Star) => level != Level::Low,
        _ => false,
    }
}

/// Whether a token stands between two values, so that a line cannot end with it. Some can
/// also stand before one.
pub fn is_operator(kind: &TokenKind) -> bool {
    can_be_unary(kind)
        || matches!(
            kind,
            TokenKind::Arrow
                | TokenKind::FatArrow
                | TokenKind::Assign
                | TokenKind::PlusEq
                | TokenKind::MinusEq
                | TokenKind::StarEq
                | TokenKind::SlashEq
                | TokenKind::SlashSlash
                | TokenKind::SlashSlashEq
                | TokenKind::PercentEq
                | TokenKind::Plus
                | TokenKind::Slash
                | TokenKind::Percent
                | TokenKind::EqEq
                | TokenKind::BangEq
                | TokenKind::Lt
                | TokenKind::LtEq
                | TokenKind::Gt
                | TokenKind::GtEq
                | TokenKind::AmpEq
                | TokenKind::Pipe
                | TokenKind::PipeEq
                | TokenKind::Caret
                | TokenKind::CaretEq
                | TokenKind::AndAnd
                | TokenKind::OrOr
        )
}

fn can_be_unary(kind: &TokenKind) -> bool {
    matches!(kind, TokenKind::Minus | TokenKind::Star | TokenKind::Amp)
}

/// Whether a value or the name of a type can end with a token.
fn ends_value(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Ident(_)
            | TokenKind::Int(_)
            | TokenKind::Float(..)
            | TokenKind::Str(_)
            | TokenKind::Char(_)
            | TokenKind::Bytes(_)
            // It stands for the whole string.
            | TokenKind::StrStart(_)
            | TokenKind::RParen
            | TokenKind::RBracket
            | TokenKind::RBrace
            | TokenKind::Question
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Null
    )
}

/// A token and what is around it.
pub struct Context<'a> {
    pub kind: &'a TokenKind,
    pub next: Option<&'a TokenKind>,
    pub last: Option<&'a TokenKind>,
    /// What it is in, or what it opens.
    pub place: Kind,
    pub is_statement: bool,
    /// Whether it begins a line on which a statement can start.
    pub has_statements: bool,
    pub touches_next: bool,
    pub pair_ends: bool,
}

/// What has to be remembered from one token to the next.
pub struct State {
    level: Level,
    /// The second half of an operator of two tokens.
    second: Option<Spacing>,
    /// Whether the last token was a word such as `case`, which is a name elsewhere.
    after_word: bool,
    /// Whether the types of `parse::<int>` are open.
    in_types: bool,
    /// Whether the last tokens are `[]`, which comes before a type.
    after_empty: bool,
    /// Whether the last token is a word such as `own`, which is a name unless a type follows.
    after_holding: bool,
    /// Whether the last token is a reserved word after a dot, which is a name there.
    after_member: bool,
}

impl State {
    pub fn new(level: Level) -> Self {
        Self {
            level,
            second: None,
            after_word: false,
            in_types: false,
            after_empty: false,
            after_holding: false,
            after_member: false,
        }
    }

    pub fn of(&mut self, context: &Context) -> Spacing {
        let spacing = match self.second.take() {
            Some(second) => second,
            None => self.of_first(context),
        };
        self.after_word = context.is_statement
            && matches!(context.kind, TokenKind::Ident(name) if name == "case" || name == "switch");
        self.after_member = context.last == Some(&TokenKind::Dot) && context.kind.word().is_some();
        self.after_empty = self.level == Level::Low
            && *context.kind == TokenKind::RBracket
            && context.last == Some(&TokenKind::LBracket);
        self.after_holding = self.level == Level::Low
            && matches!(context.kind, TokenKind::Ident(name)
                if matches!(name.as_str(), "own" | "ref" | "dono" | "propio"));
        spacing
    }

    fn of_first(&mut self, context: &Context) -> Spacing {
        use Side::{Free, Kept, Tight};

        let kind = context.kind;
        let after_value = (context.last.is_some_and(ends_value) || self.after_member)
            && !self.after_word
            && !context.has_statements;
        let next_is = |kind: &TokenKind| context.next == Some(kind) && context.touches_next;
        let before_type = if self.after_empty { Tight } else { Free };
        match kind {
            TokenKind::Plus | TokenKind::Minus
                if after_value && next_is(kind) && context.pair_ends =>
            {
                self.second = Some(Spacing {
                    is_postfix: true,
                    ..sides(Tight, Free)
                });
                sides(Tight, Tight)
            }
            TokenKind::Star if self.after_holding && context.touches_next => sides(Free, Tight),
            TokenKind::LBracket if self.after_holding && next_is(&TokenKind::RBracket) => {
                sides(Free, Tight)
            }
            _ if can_be_unary(kind) && (!after_value || self.after_empty) => {
                sides(before_type, Tight)
            }
            TokenKind::Lt if self.in_types => sides(Tight, Tight),
            TokenKind::Gt if self.in_types => {
                self.in_types = false;
                sides(Tight, Tight)
            }
            _ if is_operator(kind) => {
                let is_pair = context.touches_next
                    && (context.next).is_some_and(|next| are_one_operator(kind, next, self.level));
                if is_pair {
                    self.second = Some(sides(Tight, Free));
                }
                sides(Free, Free)
            }
            TokenKind::Bang | TokenKind::Tilde => sides(Free, Tight),
            TokenKind::Comma => sides(Tight, Free),
            // In `for ;; {`, it does not follow a value.
            TokenKind::Semicolon if context.last == Some(&TokenKind::For) => sides(Free, Free),
            TokenKind::Semicolon => sides(Tight, Free),
            TokenKind::Colon if context.next == Some(&TokenKind::Lt) => {
                // The two were apart, as in `parse: :<int>`.
                self.in_types = self.level == Level::Low && context.last == Some(kind);
                sides(Tight, Tight)
            }
            TokenKind::Colon if next_is(kind) && self.level == Level::Low => {
                self.second = Some(sides(Tight, Tight));
                self.in_types = true;
                sides(Tight, Tight)
            }
            // A slice, or what a type has to have.
            TokenKind::Colon if context.place == Kind::Square => sides(Kept, Kept),
            TokenKind::Colon => sides(Tight, Free),
            TokenKind::Question => sides(Tight, Free),
            TokenKind::Dot => match context.last {
                Some(TokenKind::Int(_) | TokenKind::DotDot) => sides(Kept, Tight),
                _ if after_value => sides(Tight, Tight),
                _ => sides(Free, Tight),
            },
            TokenKind::DotDot | TokenKind::DotDotEq => sides(Kept, Kept),
            TokenKind::LParen if context.last == Some(&TokenKind::Fn) => sides(Kept, Tight),
            TokenKind::LParen | TokenKind::LBracket if self.after_empty => sides(Tight, Tight),
            TokenKind::LParen | TokenKind::LBracket if after_value => sides(Tight, Tight),
            TokenKind::LParen | TokenKind::LBracket => sides(Free, Tight),
            TokenKind::RParen | TokenKind::RBracket => sides(Tight, Free),
            TokenKind::LBrace if context.place == Kind::Map => sides(Free, Tight),
            TokenKind::RBrace if context.place == Kind::Map => sides(Tight, Free),
            _ => sides(before_type, Free),
        }
    }
}
