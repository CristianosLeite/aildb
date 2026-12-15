//! How the texts of a call are given to a model, run by run: the
//! context of the model is made for the longest of these runs.

use aildb::embed::{TOGETHER, runs};

/// The runs as the first text of each and the one after its last.
fn cut(tokens: &[usize], most: usize) -> Vec<(usize, usize)> {
    runs(tokens, most)
        .iter()
        .map(|r| (r.start, r.end))
        .collect()
}

/// The tokens of the longest run, for which a context is made.
fn longest(tokens: &[usize], most: usize) -> usize {
    runs(tokens, most)
        .iter()
        .map(|r| tokens[r.clone()].iter().sum())
        .max()
        .unwrap_or(0)
}

#[test]
fn no_text_is_no_run() {
    assert!(cut(&[], 8192).is_empty());
}

#[test]
fn texts_that_follow_are_one_run_up_to_the_tokens() {
    assert_eq!(cut(&[3, 4, 5], 8192), [(0, 3)]);
    // a run ends before the text that would pass the most
    assert_eq!(cut(&[3, 4, 5], 8), [(0, 2), (2, 3)]);
    assert_eq!(cut(&[3, 4, 5], 7), [(0, 2), (2, 3)]);
    assert_eq!(cut(&[3, 4, 5], 6), [(0, 1), (1, 2), (2, 3)]);
    // one that reaches it exactly is taken
    assert_eq!(cut(&[3, 4, 5], 12), [(0, 3)]);
}

#[test]
fn a_run_has_no_more_texts_than_the_model_embeds_together() {
    let tokens = vec![1; 2 * TOGETHER + 5];
    assert_eq!(
        cut(&tokens, 8192),
        [
            (0, TOGETHER),
            (TOGETHER, 2 * TOGETHER),
            (2 * TOGETHER, 2 * TOGETHER + 5)
        ]
    );
}

#[test]
fn a_text_of_more_tokens_than_the_most_is_a_run_of_its_own() {
    assert_eq!(cut(&[2, 100, 2, 2], 10), [(0, 1), (1, 2), (2, 4)]);
    assert_eq!(cut(&[100], 10), [(0, 1)]);
}

#[test]
fn every_text_is_in_one_run_and_in_its_order() {
    let tokens: Vec<usize> = (0..200).map(|i| 1 + (i * 37) % 90).collect();
    for most in [1, 50, 90, 300, 8192] {
        let mut next = 0;
        for run in runs(&tokens, most) {
            assert_eq!(run.start, next);
            assert!(run.end > run.start && run.len() <= TOGETHER);
            let sum: usize = tokens[run.clone()].iter().sum();
            assert!(sum <= most || run.len() == 1, "{sum} tokens for {most}");
            next = run.end;
        }
        assert_eq!(next, tokens.len());
    }
}

/// The context is as long as the texts of a call and no longer: few
/// short texts ask for few tokens whatever the model takes, and the
/// half of what was refused asks for no more than that half, down to
/// the longest text.
#[test]
fn the_longest_run_is_what_the_texts_need() {
    assert_eq!(longest(&[3, 4, 5], 8192), 12);
    let tokens = vec![600; 40];
    assert_eq!(longest(&tokens, 8192), 7800);
    assert_eq!(longest(&tokens, 3900), 3600);
    assert_eq!(longest(&tokens, 1800), 1800);
    assert_eq!(longest(&tokens, 900), 600);
    assert_eq!(longest(&tokens, 600), 600);
}
