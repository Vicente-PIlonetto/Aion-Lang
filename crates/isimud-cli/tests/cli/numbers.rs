//! Integers and floats of every size, and their conversions.

use super::*;

#[test]
fn integers_cover_their_whole_range() {
    assert_eq!(
        output_of(
            "range",
            "println(-9223372036854775808)\nprintln(9223372036854775807)"
        ),
        "-9223372036854775808\n9223372036854775807\n"
    );
}

#[test]
fn comparisons_and_logic() {
    let body = "println(1 < 1)\nprintln(1 <= 1)\nprintln(-1 > 1)\nprintln(1 >= 2)\n\
                println(1 != 2)\nprintln(true == false)\nprintln(true || false)\nprintln(!true)";
    assert_eq!(
        output_of("logic", body),
        "false\ntrue\nfalse\nfalse\ntrue\nfalse\ntrue\nfalse\n"
    );
}

#[test]
fn every_integer_type_holds_its_whole_range() {
    let mut body = String::new();
    let mut expected = String::new();
    for bits in [8u32, 16, 32, 64] {
        let (min, max) = (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1);
        let unsigned_max = (1i128 << bits) - 1;
        body += &format!("let min{bits}: i{bits} = {min}\nprintln(min{bits})\n");
        body += &format!("let max{bits}: i{bits} = {max}\nprintln(max{bits})\n");
        body += &format!("let u{bits}x: u{bits} = {unsigned_max}\nprintln(u{bits}x)\n");
        body += &format!("println(u{bits}x > 1)\nprintln(u{bits}x / 2)\nprintln(u{bits}x % 10)\n");
        expected += &format!("{min}\n{max}\n{unsigned_max}\ntrue\n");
        expected += &format!("{}\n{}\n", unsigned_max / 2, unsigned_max % 10);
    }
    assert_eq!(output_of("int_ranges", &body), expected);
}

#[test]
fn every_integer_type_detects_overflow() {
    for (index, (ty, value, operation)) in [
        ("i8", "127", "a + 1"),
        ("i8", "-128", "-a"),
        ("i16", "-32768", "a / -1"),
        ("i32", "2147483647", "a * 2"),
        ("u8", "255", "a + 1"),
        ("u16", "0", "a - 1"),
        ("u32", "65536", "a * a"),
        ("u64", "18446744073709551615", "a + 1"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_panics(
            &format!("overflow{index}"),
            &format!("let a: {ty} = {value}\nprintln({operation})"),
            "integer overflow at t.imud:3:9",
        );
    }
    assert_panics(
        "unsigned_zero",
        "let a: u8 = 0\nprintln(1 / a)",
        "division by zero at t.imud:3:9",
    );
}

#[test]
fn floats_follow_ieee_754_and_print_round_trip() {
    let body = "let z = 0.0
    println(0.1 + 0.2); println(1.0); println(-z); println(1.0 / z); println(-1.0 / z)
    println(z / z); println(z / z == z / z); println(z / z != z / z)
    println(7.5 % 2.0); println(-7.5 % 2.0)
    println(1e15); println(1e16); println(0.00001); println(0.000001); println(1.5e300); println(5e-324)
    println(1.5 < 2); println(123456.789)";
    assert_eq!(
        output_of("floats", body),
        "0.30000000000000004\n1.0\n-0.0\ninf\n-inf\nnan\nfalse\ntrue\n1.5\n-1.5\n\
         1000000000000000.0\n1e16\n0.00001\n1e-6\n1.5e300\n5e-324\ntrue\n123456.789\n"
    );
}

#[test]
fn conversions_keep_the_value() {
    let body = "let a = 200
    println(u8(a)); println(i64(u8(a)) - 201); println(float(a) / 3)
    println(int(3.99)); println(int(-3.99)); println(u8(-0.9)); println(u8(255.9))
    println(u64(a) + 18446744073709551000); println(i8(-a + 100))
    let big: u64 = 18446744073709551615
    println(float(big)); println(int(-9223372036854775808.0))
    println(float(9007199254740993)); println(float(7 / 2))
    println(u64(18446744073709549568.0))";
    assert_eq!(
        output_of("conversions", body),
        "200\n-1\n66.66666666666667\n3\n-3\n0\n255\n18446744073709551200\n-100\n\
         1.8446744073709552e19\n-9223372036854775808\n9007199254740992.0\n3.0\n18446744073709549568\n"
    );
}

#[test]
fn conversions_that_would_change_the_value_panic() {
    for (index, (setup, conversion, ty)) in [
        ("let a = 256", "u8(a)", "u8"),
        ("let a = -1", "u64(a)", "uint"),
        ("let a: u64 = 9223372036854775808", "int(a)", "int"),
        ("let a: u8 = 128", "i8(a)", "i8"),
        ("let a = -129", "i8(a)", "i8"),
        ("let a = 9223372036854775808.0", "int(a)", "int"),
        ("let a = 256.0", "u8(a)", "u8"),
        ("let a = -1.0", "u8(a)", "u8"),
        ("let a = -129.0", "i8(a)", "i8"),
        ("let a = 0.0 / 0.0", "int(a)", "int"),
        ("let a = 18446744073709551616.0", "u64(a)", "uint"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_panics(
            &format!("conversion{index}"),
            &format!("{setup}\nprintln({conversion})"),
            &format!("value does not fit in `{ty}` at t.imud:3:9"),
        );
    }
}

#[test]
fn small_and_unsigned_types_pass_through_functions_and_loops() {
    let text = "fn main() {
        let n: u8 = 250
        for i in n..=255 { println(half(i)) }
        for i in i8(-128)..-126 { println(i) }
    }
    fn float half(n: u8) { return float(n) / 2 }";
    assert_eq!(
        output_of_program("small_types", text),
        "125.0\n125.5\n126.0\n126.5\n127.0\n127.5\n-128\n-127\n"
    );
}

#[test]
fn arithmetic_errors_panic_with_a_location() {
    let max = "9223372036854775807";
    let min = "-9223372036854775808";
    assert_panics(
        "add",
        &format!("{max} + 1"),
        "integer overflow at t.imud:2:1",
    );
    assert_panics(
        "sub",
        &format!("{min} - 1"),
        "integer overflow at t.imud:2:1",
    );
    assert_panics(
        "mul",
        &format!("{max} * 2"),
        "integer overflow at t.imud:2:1",
    );
    assert_panics(
        "neg",
        &format!("-({min})"),
        "integer overflow at t.imud:2:1",
    );
    assert_panics(
        "div",
        &format!("{min} / -1"),
        "integer overflow at t.imud:2:1",
    );
    assert_panics(
        "rem",
        &format!("{min} % -1"),
        "integer overflow at t.imud:2:1",
    );
    assert_panics("div0", "println(1 / 0)", "division by zero at t.imud:2:9");
    assert_panics("rem0", "println(1 % 0)", "division by zero at t.imud:2:9");
}

#[test]
fn wide_integers_and_f32() {
    let body = r#"let big = u128(340282366920938463463374607431768211455)
    println("{big} {[big, 1]}"); println(big / 10); println(big % 1000000007)
    let low = i128(-170141183460469231731687303715884105728)
    println(low / 7); println(low % 7); println(low + 1)
    try { println(i128("-3") * 4); println(u128("-3")) } catch e { println(e) }
    println(float(big)); println(f32(low)); println(u128(3e38)); println(i128(-2.5))
    var many = [i128(5), low, -3]; many.sort(); println(many); println(many[u128(1)])
    for i in i128(9223372036854775807)..=9223372036854775808 { println(i * i) }"#;
    assert_eq!(
        output_of("wide", body),
        "340282366920938463463374607431768211455 [340282366920938463463374607431768211455, 1]\n\
         34028236692093846346337460743176821145\n279632276\n\
         -24305883351495604533098186245126300818\n-2\n\
         -170141183460469231731687303715884105727\n-12\ncannot convert \"-3\" to `u128`\n3.402823669209385e38\n\
         -1.7014118e38\n300000000000000012135895401846682943488\n-2\n\
         [-170141183460469231731687303715884105728, -3, 5]\n-3\n\
         85070591730234615847396907784232501249\n85070591730234615865843651857942052864\n"
    );

    let body = r#"let x: f32 = 0.1; let sum = x + 0.2
    println(sum); println(float(x)); println(f32(0.7)); println(int(f32(2.5))); println(-x)
    var some = [f32(3.5), -1, 0.1]; some.sort(); println(some); println(some.find(0.1))
    try { println(f32("3.4028235e38")) } catch e { println(e) }; println(x < 0.2); let huge = 1e300; println(f32(huge)); println(x / 3)"#;
    assert_eq!(
        output_of("f32", body),
        "0.3\n0.10000000149011612\n0.7\n2\n-0.1\n[-1.0, 0.1, 3.5]\n1\n3.4028235e38\ntrue\n\
         inf\n0.033333335\n"
    );
}

#[test]
fn high_level_division_keeps_f32() {
    let dir = workdir("f32_high");
    let text = "x = f32(1)\nx /= 3\nprintln(x)\nprintln(1 / x)\nprintln(x / 1.5)\n\
                half: f32 = 1 / 2\nprintln(half)\nprintln(x / 1.5 / float(1))\n";
    fs::write(dir.join("t.imud"), text).unwrap();
    let out = isimud(&dir, &["run", "t.imud"]);
    let expected = "0.33333334\n3.0\n0.22222222\n0.5\n0.2222222238779068\n";
    assert_eq!(
        (stdout(&out).as_str(), stderr(&out).as_str()),
        (expected, "")
    );
}

#[test]
fn wide_integers_panic_when_they_do_not_fit() {
    let max = "170141183460469231731687303715884105727";
    for (name, body, message) in [
        (
            "add",
            format!("println(i128({max}) + one)"),
            "integer overflow",
        ),
        (
            "mul",
            format!("println(i128({max}) * (one + 1))"),
            "integer overflow",
        ),
        (
            "neg",
            "println(-(-i128(2) * 85070591730234615865843651857942052864 * one))".into(),
            "integer overflow",
        ),
        ("div", "println(one / (one - 1))".into(), "division by zero"),
        (
            "fit",
            "println(u128(-one))".into(),
            "value does not fit in `u128`",
        ),
        (
            "narrow",
            "println(int(one * 9223372036854775808))".into(),
            "value does not fit in `int`",
        ),
        (
            "index",
            "println([1][one * 18446744073709551616])".into(),
            "index out of range",
        ),
    ] {
        let out = run_main(
            &format!("wide_{name}"),
            &format!("let one = i128(1)\n{body}"),
        );
        let expected = format!("panic: {message} at t.imud:3:");
        assert!(
            stderr(&out).starts_with(&expected),
            "{body}: {}",
            stderr(&out)
        );
    }
}

#[test]
fn high_level_division_is_that_of_python() {
    let text = "\
levelDefine: high
println(7 / 2)
println(6 / 2)
println(7 // 2)
println(-7 // 2)
println(7 // -2)
println(-7 % 3)
println(7 % -3)
println(-6 % 3)
println((-9223372036854775807 - 1) % -1)
println(5 % -1)
println(u8(200) / u8(100))
println(3 / 1.5)
println(7.5 // 2.0)
println(-7.5 // 2.0)
println(-7.5 % 2.0)
println(-5.0 // (1.0 / 0.0))
println(1.0 // 0.1)
println(1.0 / 0.0)
x = 7.0
x /= 2
println(x)
n = 9
n //= 2
println(n)
println(average(10, 8, 7))
println((1 +
    2) // 2)
half: float = 1 / 2
println(half)
fn average(a, b, c): return (a + b + c) / 3
";
    let out = with_files("pydiv", &[("a.imud", text)], &["run", "a.imud"]);
    assert_eq!(stderr(&out), "");
    let expected = "3.5\n3.0\n3\n-4\n-4\n2\n-2\n0\n0\n0\n2.0\n2.0\n3.0\n-4.0\n0.5\n-1.0\n9.0\ninf\n3.5\n4\n8.333333333333334\n1\n0.5\n";
    assert_eq!(stdout(&out), expected);
    let low =
        "levelDefine: low\nfn main() {\n    println(-7 / 2) // cut off\n    println(-7 % 3)\n}\n";
    let out = with_files("lowdiv", &[("a.imud", low)], &["run", "a.imud"]);
    assert_eq!(stdout(&out), "-3\n-1\n");
    for (line, reason) in [
        ("println(1 / n)", "division by zero"),
        ("println(1.5 / n)", "division by zero"),
        ("println(1 // n)", "division by zero"),
        ("println(1 % n)", "division by zero"),
        (
            "println((-9223372036854775807 - 1) // (n - 1))",
            "integer overflow",
        ),
    ] {
        let text = format!("levelDefine: high\nn = 0\n{line}\n");
        let out = with_files("divpanic", &[("a.imud", &text)], &["run", "a.imud"]);
        assert!(stderr(&out).contains(reason), "{line}: {}", stderr(&out));
    }
}

#[test]
fn low_files_convert_like_rust() {
    let text = "levelDefine: low\nfn main() throws {\n    let a: i32 = 200;\n    println(a as u8);\n    \
                println(-7.9 as i64);\n    println(a as f64 / 3.0);\n    println(\" 42 \".parse::<i32>() + 1);\n    \
                println(\"2.5\".parse::<f64>());\n    \
                for text in [\"x\", \"300\"] { try { println(text.parse::<u8>()); } catch error { println(error); } }\n    \
                try { println(\"y\".parse::<i64>()); } catch error { println(error); }\n    \
                try { println(\"z\".parse::<f64>()); } catch error { println(error); }\n    \
                println((a + 100) as u8);\n}\n";
    let text = text.replacen('\n', "\nimport std.string\n", 1);
    let out = with_files("lowconvert", &[("a.imud", &text)], &["run", "a.imud"]);
    let expected = "200\n-7\n66.66666666666667\n43\n2.5\ncannot convert \"x\" to `u8`\n\
                    cannot convert \"300\" to `u8`\ncannot convert \"y\" to `i64`\ncannot convert \"z\" to `f64`\n";
    assert_eq!(stdout(&out), expected);
    assert_eq!(
        stderr(&out),
        "panic: value does not fit in `u8` at a.imud:13:13\n"
    );
}

#[test]
fn the_first_and_last_integers_become_text() {
    let text = "\
let most: u64 = 18446744073709551615
for n in [-9223372036854775808, -10, -1, 0, 9, 10, 9223372036854775807] { println(\"<{n}>\" + \"\") }
println(\"<{most}>\" + \"\")";
    let expected = "<-9223372036854775808>\n<-10>\n<-1>\n<0>\n<9>\n<10>\n<9223372036854775807>\n\
                    <18446744073709551615>\n";
    assert_eq!(output_of("texts_of_integers", text), expected);
}
