//! The assigned number forms keep the plain results and reject invalid exact inputs.

use ricemath_sht::{
    Complex, ExactNumber, Fraction, apodised_cap, apodised_cap_ratio, gaussian_smooth,
    gaussian_smooth_ratio, inverse_laplacian, inverse_laplacian_ratio, laplacian, laplacian_ratio,
    legendre_value, legendre_value_ratio, spin_value, spin_value_ratio, synthesis_at,
    synthesis_at_ratio,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn assigned_lists_have_no_unknown_cells_and_explain_missing_forms() {
    // Given the assigned lists, when each row is read, then every missing form has a reason.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        return;
    }
    for module in [
        "legendre",
        "masked/mod",
        "quadrature",
        "rings",
        "rotation",
        "spin",
        "transform",
        "uncertainty",
        "vector/mod",
        "wigner3j/mod",
    ] {
        let path = root.join(format!("docs/number-forms/{module}.tsv"));
        let text = std::fs::read_to_string(path).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: {line}");
            }
            if cells[4] != "-" {
                assert!(!cells[7].is_empty(), "{module}: {line}");
            }
        }
    }
}

#[test]
fn scalar_ratios_and_32_and_64_bit_integers_keep_plain_bits() {
    // Given exact inputs, when scalar forms run, then their bits match the plain functions.
    assert_eq!(
        legendre_value_ratio(1, 2, (1_i64, 3)).unwrap().to_bits(),
        legendre_value::<f64>(1, 2, 1.0 / 3.0).unwrap().to_bits()
    );
    assert_eq!(
        legendre_value_ratio(0, 2, 0_i32).unwrap().to_bits(),
        legendre_value::<f64>(0, 2, 0.0).unwrap().to_bits()
    );
    assert_eq!(
        spin_value_ratio(1, 1, 2, 1_i64).unwrap().to_bits(),
        spin_value::<f64>(1, 1, 2, 1.0).unwrap().to_bits()
    );
    assert_eq!(
        spin_value_ratio(-1, 1, 2, (1_i64, 3)).unwrap().to_bits(),
        spin_value::<f64>(-1, 1, 2, 1.0 / 3.0).unwrap().to_bits()
    );
    assert_eq!(
        apodised_cap_ratio((3_i64, 4), 1_i32, (1_i64, 2))
            .unwrap()
            .to_bits(),
        apodised_cap::<f64>(0.75, 1.0, 0.5).unwrap().to_bits()
    );
    let coefficients = [Complex::new(1.0, 0.0); 3];
    assert_eq!(
        synthesis_at_ratio(&coefficients, 1, (1_i64, 3), (1_i64, 2))
            .unwrap()
            .to_bits(),
        synthesis_at(&coefficients, 1, 1.0 / 3.0, 0.5)
            .unwrap()
            .to_bits()
    );
}

#[test]
fn diagonal_ratios_keep_each_output_bit() {
    // Given nonzero coefficients, when exact radii are used, then every output bit is unchanged.
    for operation in 0..3 {
        let mut exact = [Complex::new(1.0, 0.0); 6];
        let mut plain = exact;
        match operation {
            0 => {
                laplacian_ratio(&mut exact, 2, (3_i64, 2)).unwrap();
                laplacian(&mut plain, 2, 1.5).unwrap();
            }
            1 => {
                inverse_laplacian_ratio(&mut exact, 2, (3_i64, 2)).unwrap();
                inverse_laplacian(&mut plain, 2, 1.5).unwrap();
            }
            _ => {
                gaussian_smooth_ratio(&mut exact, 2, (3_i64, 2), (1_i64, 3)).unwrap();
                gaussian_smooth(&mut plain, 2, 1.5, 1.0 / 3.0).unwrap();
            }
        }
        for (a, b) in exact.iter().zip(plain) {
            assert_eq!(
                (a.re.to_bits(), a.im.to_bits()),
                (b.re.to_bits(), b.im.to_bits())
            );
        }
    }
}

#[test]
fn invalid_exact_inputs_fail_before_mutating_coefficients() {
    // Given invalid exact inputs, when a ratio form runs, then it fails and preserves the output.
    assert!(legendre_value_ratio(0, 0, (1_i64, 0)).is_err());
    assert!(spin_value_ratio(0, 0, 0, (1_i64, 0)).is_err());
    assert!(apodised_cap_ratio((1_i64, 0), 1_i32, 0_i32).is_err());
    let seed = [Complex::new(1.0, 0.0); 3];
    let mut out = seed;
    assert!(laplacian_ratio(&mut out, 1, (1_i64, 0)).is_err());
    assert_eq!(out, seed);
    assert!(inverse_laplacian_ratio(&mut out, 1, 9_007_199_254_740_993_i64).is_err());
    assert_eq!(out, seed);
    assert!(gaussian_smooth_ratio(&mut out, 1, 1_i32, (1_i64, 0)).is_err());
    assert_eq!(out, seed);
}

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    // Given integers and ratios, when they convert to f64, then only exact f64 values convert.
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

fn python_present() -> bool {
    Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|run| run.status.success())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    // Given a new public function, when the check runs, then it names the function and the open cell.
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !python_present() {
        println!("number forms: python3 is absent; the check is skipped");
        return;
    }
    if !here.join("tools").is_dir() {
        println!("number forms: the folder tools/ is absent; the check is skipped");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}
