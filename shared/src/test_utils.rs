use std::fmt::Debug;

#[inline]
pub fn assert_day<Input, O>(input: &Input, calc: fn(&Input) -> O, expected: O)
where
    O: PartialEq + Debug,
    Input: ?Sized,
{
    let result = calc(input);
    assert_eq!(
        result, expected,
        "Expected output of {:?}, but was {:?}",
        expected, result
    );
}
