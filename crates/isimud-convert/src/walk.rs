//! Goes through the syntax tree.

use isimud_ast::{Block, Case, Expr, ExprKind, Pattern, Program, Step, Stmt, TemplatePart};

/// The blocks directly in a statement.
pub fn blocks(statement: &Stmt) -> Vec<&Block> {
    match statement {
        Stmt::ForSteps { body, .. }
        | Stmt::While { body, .. }
        | Stmt::Loop { body }
        | Stmt::DoWhile { body, .. }
        | Stmt::For { body, .. }
        | Stmt::ForEach { body, .. }
        | Stmt::Unsafe(body)
        | Stmt::Lock { body, .. }
        | Stmt::Defer(body) => vec![body],
        Stmt::If {
            branches,
            otherwise,
        } => branches
            .iter()
            .map(|branch| &branch.body)
            .chain(otherwise)
            .collect(),
        Stmt::Labeled { statement, .. } => blocks(statement),
        Stmt::LoopElse {
            statement,
            otherwise,
        } => {
            let mut found = blocks(statement);
            found.push(otherwise);
            found
        }
        Stmt::Match {
            cases, otherwise, ..
        } => cases
            .iter()
            .map(|case| &case.body)
            .chain(otherwise)
            .collect(),
        Stmt::Try {
            body,
            handlers,
            last,
        } => [body]
            .into_iter()
            .chain(handlers.iter().map(|handler| &handler.body))
            .chain(last)
            .collect(),
        _ => Vec::new(),
    }
}

/// Every statement in a block, also in those inside it.
pub fn statements<'a>(block: &'a Block, found: &mut dyn FnMut(&'a Stmt)) {
    for statement in &block.statements {
        within(statement, found);
    }
}

fn within<'a>(statement: &'a Stmt, found: &mut dyn FnMut(&'a Stmt)) {
    found(statement);
    match statement {
        Stmt::Labeled { statement, .. } => within(statement, found),
        Stmt::LoopElse {
            statement,
            otherwise,
        } => {
            within(statement, found);
            statements(otherwise, found);
        }
        Stmt::Together(parts) | Stmt::Unpack { parts, .. } => {
            for part in parts {
                within(part, found);
            }
        }
        Stmt::ForSteps {
            first, step, body, ..
        } => {
            for part in first.iter().chain(step) {
                within(part, found);
            }
            statements(body, found);
        }
        _ => {
            for block in blocks(statement) {
                statements(block, found);
            }
        }
    }
}

/// The values directly in a statement, not those of the statements inside it.
pub fn values(statement: &Stmt) -> Vec<&Expr> {
    match statement {
        Stmt::Let { value, .. } | Stmt::Expr(value) | Stmt::Unpack { value, .. } => vec![value],
        Stmt::Assign { target, value, .. } => {
            let mut found = steps(&target.steps);
            found.push(value);
            found
        }
        Stmt::Return { value, .. } => value.iter().collect(),
        Stmt::ForSteps { condition, .. } => condition.iter().collect(),
        Stmt::If { branches, .. } => branches.iter().map(|branch| &branch.condition).collect(),
        Stmt::While { condition, .. } | Stmt::DoWhile { condition, .. } => vec![condition],
        Stmt::For { start, end, .. } => vec![start, end],
        Stmt::ForEach { list, .. } => vec![list],
        Stmt::Lock { shared, .. } => vec![shared],
        Stmt::Throw { error, .. } => vec![error],
        Stmt::Match { subject, cases, .. } => {
            let mut found = vec![subject];
            found.extend(in_cases(cases));
            found
        }
        _ => Vec::new(),
    }
}

pub fn steps(steps: &[Step]) -> Vec<&Expr> {
    let index = |step: &'_ Step| matches!(step, Step::Index(_));
    let found = steps.iter().filter(|step| index(step));
    found
        .map(|step| match step {
            Step::Index(index) => index,
            _ => unreachable!("only these were kept"),
        })
        .collect()
}

/// The values in the patterns and conditions of some cases.
pub fn in_cases(cases: &[Case]) -> Vec<&Expr> {
    let mut found = Vec::new();
    for case in cases {
        for pattern in &case.patterns {
            match pattern {
                Pattern::Literal(value) => found.push(value),
                Pattern::Range { start, end, .. } => found.extend([start, end]),
                Pattern::Variant { .. } | Pattern::Type { .. } => {}
            }
        }
        found.extend(&case.guard);
    }
    found
}

/// The values directly in another one.
pub fn inside(value: &Expr) -> Vec<&Expr> {
    match &value.kind {
        ExprKind::Template(parts) => parts
            .iter()
            .filter_map(|part| match part {
                TemplatePart::Value(value) => Some(value),
                TemplatePart::Text(_) => None,
            })
            .collect(),
        ExprKind::Unary { operand, .. } => vec![operand],
        ExprKind::Binary { lhs, rhs, .. } => vec![lhs, rhs],
        ExprKind::Call { args, .. } => args.iter().map(|arg| &arg.value).collect(),
        ExprKind::Method { base, args, .. } => {
            let args = args.iter().map(|arg| &arg.value);
            [&**base].into_iter().chain(args).collect()
        }
        ExprKind::Field { base, .. } => vec![base],
        ExprKind::List(values) | ExprKind::Tuple(values) => values.iter().collect(),
        ExprKind::Repeat { value, .. } | ExprKind::Convert { value, .. } => vec![value],
        ExprKind::Map { keys, values } => {
            keys.iter().zip(values).flat_map(|(k, v)| [k, v]).collect()
        }
        ExprKind::Index { base, index } => vec![base, index],
        ExprKind::Slice {
            base,
            start,
            end,
            step,
        } => {
            let ends = [start, end, step].into_iter().flatten().map(|end| &**end);
            [&**base].into_iter().chain(ends).collect()
        }
        ExprKind::Conditional {
            condition,
            value,
            otherwise,
        } => vec![value, condition, otherwise],
        ExprKind::Match {
            subject,
            cases,
            otherwise,
        } => {
            let mut found = vec![&**subject];
            for case in cases {
                found.extend(in_cases(std::slice::from_ref(case)));
                found.extend(case.body.statements.iter().flat_map(values));
            }
            let last = otherwise.iter().flat_map(|block| &block.statements);
            found.extend(last.flat_map(values));
            found
        }
        ExprKind::Chain { first, rest } => {
            let rest = rest.iter().map(|(_, value)| value);
            [&**first].into_iter().chain(rest).collect()
        }
        ExprKind::Comprehension {
            key,
            value,
            clauses,
        } => {
            let mut found: Vec<&Expr> = key.iter().map(|key| &**key).collect();
            found.push(value);
            for clause in clauses {
                found.push(&clause.list);
                found.extend(clause.end.iter().map(|(end, _)| end));
                found.extend(&clause.conditions);
            }
            found
        }
        _ => Vec::new(),
    }
}

/// Every value in another one, that one included. Not those in functions without a name.
pub fn deep<'a>(value: &'a Expr, found: &mut dyn FnMut(&'a Expr)) {
    found(value);
    for value in inside(value) {
        deep(value, found);
    }
}

/// Every value of a file.
pub fn all_values<'a>(program: &'a Program, found: &mut dyn FnMut(&'a Expr)) {
    let closures = program.closures.iter().map(|closure| &closure.function);
    for function in program.functions.iter().chain(closures) {
        statements(&function.body, &mut |statement| {
            for value in values(statement) {
                deep(value, found);
            }
        });
        for value in function
            .params
            .iter()
            .filter_map(|param| param.default.as_ref())
        {
            deep(value, found);
        }
    }
    let fields = program.structs.iter().flat_map(|found| &found.fields);
    let defaults = fields.filter_map(|field| field.default.as_ref());
    for value in program
        .constants
        .iter()
        .map(|constant| &constant.value)
        .chain(defaults)
    {
        deep(value, found);
    }
}
