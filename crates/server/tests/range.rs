use tg_server::serve::range;

#[test]
fn reads_the_parts_browsers_ask_for() {
    assert_eq!(range("bytes=0-", 100), Some((0, 100)));
    assert_eq!(range("bytes=0-1", 100), Some((0, 2)));
    assert_eq!(range("bytes=40-999", 100), Some((40, 100)));
    assert_eq!(range("bytes=-30", 100), Some((70, 100)));
    assert_eq!(range("bytes=-300", 100), Some((0, 100)));
}

#[test]
fn ignores_parts_that_make_no_sense() {
    for bad in ["", "bytes=", "bytes=-", "bytes=9-3", "bytes=100-", "bytes=a-b", "bytes=0-1,4-5", "lines=0-1"] {
        assert_eq!(range(bad, 100), None, "{bad}");
    }
    assert_eq!(range("bytes=0-", 0), None);
    assert_eq!(range("bytes=1-18446744073709551615", 100), Some((1, 100)));
}
