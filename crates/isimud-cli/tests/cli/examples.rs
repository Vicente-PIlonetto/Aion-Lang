//! The programs of `examples` print what they should.

use super::*;

#[test]
fn the_expressions_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/high/expressions.imud"]);
    assert_eq!(
        stdout(&out),
        "7\n9\n3.5\n-4\n1\n1280\ntrue\nfalse\nOlá, {mundo} \u{1F985}\n"
    );
}

#[test]
fn the_functions_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/high/functions.imud"]);
    assert_eq!(stdout(&out), "43\nfalse\n");
}

#[test]
fn the_primes_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/high/primes.imud"]);
    assert_eq!(stdout(&out), "2\n3\n5\n7\n11\n13\n17\n19\n23\n29\n10\n");
}

#[test]
fn the_numbers_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/high/numbers.imud"]);
    assert_eq!(stdout(&out), "160\n97.7\n97\n");
}

#[test]
fn runs_the_generics_example() {
    let out = isimud(&repo_root(), &["run", "examples/high/generics.imud"]);
    assert_eq!(
        stdout(&out),
        "Pair(left: 30, right: \"age\")\nages: 41\nprices: 2.5\nempty: nothing\n",
        "{}",
        stderr(&out)
    );
}

#[test]
fn runs_the_enums_example() {
    let out = isimud(&repo_root(), &["run", "examples/high/enums.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "a circle, 3.0 wide\na rectangle of 2.0 by 3.0\nnothing\n"
    );
}

#[test]
fn runs_the_structs_example() {
    let out = isimud(&repo_root(), &["run", "examples/high/structs.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "small: radius 0.5 at (1.0, 2.0)\nlarge: radius 2.0 at (11.0, 2.0)\n"
    );
}

#[test]
fn the_strings_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/high/strings.imud"]);
    assert_eq!(
        stdout(&out),
        "Hello, Isimud! 6 * 7 = 42\n================\n3... 2... 1... go!\n"
    );
}

#[test]
fn the_modules_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/modules/main.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "Area: 12.56636\n25\n");

    let indirect = "examples/modules/../modules/main.imud";
    let out = isimud(&repo_root(), &["check", indirect]);
    assert_eq!(stderr(&out), "");
}

#[test]
fn the_lists_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/high/lists.imud"]);
    assert_eq!(
        stdout(&out),
        "Ana: 8.25 from [9.0, 7.5]\nBia: 9.0 from [8.0, 10.0]\n"
    );
}

#[test]
fn the_errors_example_works() {
    let out = isimud(&repo_root(), &["run", "examples/high/errors.imud"]);
    let expected = "10 for 2: 5.0 each\n10 for 0: nobody to share with\n\
                    7 for 2: 3.5 each\n7 for 0: nobody to share with\n";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn the_input_example_works() {
    let text = fs::read_to_string(repo_root().join("examples/high/input.imud")).unwrap();
    let out = run_with_input("inputexample", &text, b"Ana\n10\nten\n7.5\n\n");
    assert_eq!(
        stdout(&out),
        "Your name: Grades of Ana, one on each line. An empty line ends them.\n\
         cannot convert \"ten\" to `float`\nAverage: 8.75\n",
        "{}",
        stderr(&out)
    );
    let saved = fs::read_to_string(workdir_of("inputexample").join("grades.txt")).unwrap();
    assert_eq!(saved, "Ana: 8.75\n");
}

#[test]
fn runs_the_shapes_example() {
    let out = isimud(&repo_root(), &["run", "examples/high/shapes.imud"]);
    let expected = "point of 0.0\nwall of 12.0\ndoor of 8.0, open\n";
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
}

/// Each program of `examples/algorithms` writes what is in the folder `expected`.
#[test]
fn algorithms_give_the_right_answers() {
    let folder = repo_root().join("examples/algorithms");
    let mut count = 0;
    for entry in fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_none_or(|extension| extension != "isimud")
        {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let wanted = fs::read_to_string(folder.join(format!("expected/{name}.txt"))).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let found = output_without_leaks(&format!("algorithm_{name}"), &text);
        assert_eq!(found, wanted.replace("\r\n", "\n"), "{name}");
        count += 1;
    }
    assert!(count >= 9, "only {count} programs were found");
}

#[test]
fn the_examples_with_windows_pass_their_tests() {
    for name in ["window", "folder_sizes"] {
        let out = isimud(
            &repo_root(),
            &["test", &format!("examples/high/{name}.imud")],
        );
        assert_eq!(stderr(&out), "", "{name}");
        assert!(stdout(&out).ends_with("\n1 passed\n"), "{}", stdout(&out));
    }
}

#[test]
fn runs_the_javascript_example() {
    let out = isimud(&repo_root(), &["run", "examples/high/javascript.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "Coffee $1,234.50\nRice $32.00\nisimud.dev 3\n5000 true true\n"
    );
}

#[test]
fn runs_the_python_example() {
    let out = isimud(&repo_root(), &["run", "examples/high/python.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(
        stdout(&out),
        "Ana 7.5 7.5\nBia 9.333333333333334 9.5\n{\"students\": 2, \"best\": 10.0}\n"
    );
}
