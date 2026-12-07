use super::*;

pub(crate) fn sqlite_boolean_constant(expr: &Expr) -> Option<bool> {
    let Expr::Binary(lhs, op @ (ast::Operator::And | ast::Operator::Or), rhs) = expr else {
        return None;
    };
    let decides = *op == ast::Operator::Or;
    (literal_truth(lhs) == Some(decides) || literal_truth(rhs) == Some(decides)).then_some(decides)
}

fn literal_truth(expr: &Expr) -> Option<bool> {
    match unwrap_parens(expr).ok()? {
        Expr::Literal(ast::Literal::True) => Some(true),
        Expr::Literal(ast::Literal::False) => Some(false),
        // SQLite only marks small integer tokens as immediate values. A sign,
        // COLLATE, or digit separator keeps the value out of this fold.
        Expr::Literal(ast::Literal::Numeric(text)) if !text.contains('_') => {
            match parse_numeric_literal(text).ok()? {
                Value::Numeric(Numeric::Integer(value))
                    if (0..=i64::from(i32::MAX)).contains(&value) =>
                {
                    Some(value != 0)
                }
                _ => None,
            }
        }
        _ => None,
    }
}
