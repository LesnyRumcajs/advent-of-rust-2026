use paste::paste;
macro_rules! solution_day {
    ($day:ident,$part1:expr,$part2:expr) => {
        paste! {
            #[test]
            fn [<solution_ $day>]() {
            use assert_cmd::prelude::*;
            use assert_cmd::cargo::cargo_bin_cmd;

            cargo_bin_cmd!(stringify!($day))
                .pipe_stdin(format!("inputs/{}/input.txt", stringify!($day)))
                .unwrap()
                .unwrap()
                .assert()
                .success()
                .stdout(concat!($part1, "\n", $part2, "\n"));
            }
        }
    };
}

solution_day!(day1, "239018234", "136246968");
solution_day!(day2, "3568", "5845");
solution_day!(day3, "281", "944");
solution_day!(day4, "8005", "1965");
solution_day!(day5, "22560", "38494475");
solution_day!(day6, "1347", "33,41");
solution_day!(day7, "17147,16737", "-1,-1");
