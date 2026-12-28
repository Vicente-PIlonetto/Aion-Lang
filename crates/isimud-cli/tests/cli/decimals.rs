//! `decimal`, whose digits are exact.

use super::*;

#[test]
fn decimals_keep_their_digits() {
    let program = r#"levelDefine: high
import std.math
price: decimal = 19.90
println(price, price * 3, price + 1, 1 - price, -price)
println(decimal("0.1") + decimal("0.2") == decimal("0.3"))
println(price / 4, decimal(10) / 3, decimal(2) / 3, 1 / decimal(8), decimal("5.00") / 2)
println(decimal(-7) // 2, decimal(-7) % 2, decimal("7.5") % 2)
println(decimal("1.0") == decimal("1.00"), decimal("1.0") < decimal("1.01"), price > 19)
println(round(decimal("2.665"), 2), round(decimal("2.675"), 2), round(decimal("1250"), -2))
println(round(decimal("2.5")), round(price), math.round_to(decimal("-0.125"), 2))
println(int(price), float(price), str(price) + "!", decimal(0.1), decimal(1.5e-7))
n = 3
println(price * n, n * price, abs(-price), sum([price, price]), max(price, decimal(20)))
prices = [decimal("3.10"), decimal("-1"), decimal("3.1"), decimal("0.05")]
prices.sort()
println(prices, decimal("3.100") in prices, sorted(prices)[0])
println(decimal("  -12.50 "), decimal("1e3"), decimal("-1.5E-3"), decimal(".5"))
if decimal("0.00"): println("no")
else: println("zero")
total: decimal = 0
for i in 0..1000: total += 0.1
println(total)
println(1.5 if n == 4 else price)
"#;
    let expected = "19.90 59.70 20.90 -18.90 -19.90\n\
        true\n\
        4.975 3.3333333333333333333333333333333333333 0.66666666666666666666666666666666666667 0.125 2.50\n\
        -4 1 1.5\n\
        true true true\n\
        2.66 2.68 1200\n\
        2 20 -0.12\n\
        19 19.9 19.90! 0.1 0.00000015\n\
        59.70 59.70 19.90 39.80 20\n\
        [-1, 0.05, 3.10, 3.1] true -1\n\
        -12.50 1000 -0.0015 0.5\n\
        zero\n\
        100.0\n\
        19.90\n";
    assert_eq!(output_of_program("decimals_high", program), expected);
}

#[test]
fn decimals_work_in_every_kind_of_value() {
    let program = r#"levelDefine: medium
import std.string
const TAX: decimal = 0.18
var highest: decimal = -1.50
struct Item { name: string, price: decimal, paid: decimal = 0.00 }
fn decimal with_tax(value: decimal) { return value + value * TAX }
fn (decimal, int) pair(value: decimal) { return (value, 2) }
fn main() throws {
    let item = Item(name: "pen", price: 1.50)
    println(item)
    println(item == Item(name: "pen", price: 1.5))
    println(with_tax(item.price))
    let prices = {"a": item.price, "b": TAX}
    println(prices)
    let (value, count) = pair(2.25)
    println(value * decimal(count))
    highest += 2
    println(highest)
    var held: any = value
    println(held)
    match held { decimal as found => println(found + 1), else => println("other") }
    println(await async with_tax(100))
    println((value, 1) < (value, 2))
    println(type_name(value))
}
"#;
    let expected = "Item(name: \"pen\", price: 1.50, paid: 0.00)\ntrue\n1.7700\n\
        {\"a\": 1.50, \"b\": 0.18}\n4.50\n0.50\n2.25\n3.25\n118.00\ntrue\ndecimal\n";
    assert_eq!(output_without_leaks("decimals_medium", program), expected);
    let low = r#"levelDefine: low
import std.memory
struct Line { amount: decimal, code: u8 }
fn main() {
    var x: decimal = 3.05;
    let cents: i64 = (x * 100) as i64;
    println("{cents} {7 as i32 as decimal} {x as f64} {x as f32} {1.25 as decimal}");
    println(340282366920938463463374607431768 as u128 as decimal);
    try { println("4.20".parse::<decimal>() + 1); } catch { println("no"); }
    var many: [decimal; 3] = [1.5, 2.5, 0];
    many[2] = many[0] + many[1];
    println(many);
    println(memory.size_of::<Line>());
    unsafe {
        let place: *decimal = &x;
        *place = *place / 2;
        println(x);
        let lines: *Line = memory.alloc::<Line>(2);
        lines[1].amount = 9.99;
        println(lines[0].amount + lines[1].amount);
        memory.free(lines);
    }
}
"#;
    assert_eq!(
        output_of_program("decimals_low", low),
        "305 7 3.05 3.05 1.25\n340282366920938463463374607431768\n5.20\n[1.5, 2.5, 4.0]\n32\n1.525\n9.99\n"
    );
}

#[test]
fn decimals_stop_where_digits_would_be_lost() {
    let most = "99999999999999999999999999999999999999";
    for (body, message) in [
        (
            format!("let x: decimal = {most}; println(x + 1)"),
            "decimal overflow",
        ),
        (
            format!("let x: decimal = {most}; println(x * x)"),
            "decimal overflow",
        ),
        (
            "let x: decimal = 0; println(1.5 / x)".into(),
            "division by zero",
        ),
        (
            "let x: decimal = 0; println(1.5 % x)".into(),
            "division by zero",
        ),
        (
            "let x: decimal = 300; println(u8(x))".into(),
            "value does not fit in `u8`",
        ),
        (
            "let x = 1e60; println(decimal(x))".into(),
            "value does not fit in `decimal`",
        ),
        (
            "let x = 0.0; println(decimal(x / x))".into(),
            "value does not fit in `decimal`",
        ),
    ] {
        let out = run_main("decimals_lost", &body);
        assert_eq!(out.status.code(), Some(101), "{body}");
        assert!(stderr(&out).contains(message), "{body}: {}", stderr(&out));
    }
    for text in [
        "",
        "abc",
        "1.2.3",
        "0.123456789012345678901234567890123456789",
        "nan",
        "-",
        "1e",
        "1e40",
        ".",
    ] {
        let program = format!(
            "levelDefine: high\ntry: println(decimal(\"{text}\"))\nexcept error: println(error)\n"
        );
        assert_eq!(
            output_of_program("decimals_text", &program),
            format!("cannot convert \"{text}\" to `decimal`\n")
        );
    }
    // What does not fit after the point is rounded, to the even neighbor.
    let rounded = "let x: decimal = 1234567890123456789012345678901234567.5; println(x * 0.5)
        let y: decimal = -0.00000000000000000000000000000000000005; println(y * 0.5)";
    assert_eq!(
        output_of("decimals_rounded", rounded),
        "617283945061728394506172839450617283.75\n-0.00000000000000000000000000000000000002\n"
    );
}
