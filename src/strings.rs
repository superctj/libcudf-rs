//! String attributes and search.

use crate::device_resource::resource_ref;
use crate::stream::stream_ref;
use crate::{CuDFColumn, CuDFColumnView, CuDFError};
use libcudf_sys::ffi;

/// Bytes in each string (its UTF-8 length), as an Int32 column. NULL stays NULL. Errors
/// if `column` isn't a strings column.
pub fn count_bytes(column: &CuDFColumnView) -> Result<CuDFColumn, CuDFError> {
    let execution_stream = column.execution_stream();
    // SAFETY: `execution_stream` outlives `stream`, which is used only during this call.
    let stream = unsafe { execution_stream.view()? };
    let mr = ffi::get_current_device_resource_ref();
    let inner = ffi::strings_count_bytes(column.inner(), stream_ref(&stream)?, resource_ref(&mr)?)?;
    CuDFColumn::try_from_inner_on_stream(inner, execution_stream)
}

/// Characters (Unicode code points) in each string, as an Int32 column. NULL stays NULL.
/// Errors if `column` isn't a strings column.
pub fn count_characters(column: &CuDFColumnView) -> Result<CuDFColumn, CuDFError> {
    let execution_stream = column.execution_stream();
    // SAFETY: `execution_stream` outlives `stream`, which is used only during this call.
    let stream = unsafe { execution_stream.view()? };
    let mr = ffi::get_current_device_resource_ref();
    let inner =
        ffi::strings_count_characters(column.inner(), stream_ref(&stream)?, resource_ref(&mr)?)?;
    CuDFColumn::try_from_inner_on_stream(inner, execution_stream)
}

/// Characters (Unicode code points) `start..stop` of each string, counted from 0 (`stop`
/// `None`: to the end of the string); positions past the end give fewer characters or an
/// empty string. NULL stays NULL. Errors if `column` isn't a strings column.
pub fn slice_strings(
    column: &CuDFColumnView,
    start: i32,
    stop: Option<i32>,
) -> Result<CuDFColumn, CuDFError> {
    let execution_stream = column.execution_stream();
    // SAFETY: `execution_stream` outlives `stream`, which is used only during this call.
    let stream = unsafe { execution_stream.view()? };
    let mr = ffi::get_current_device_resource_ref();
    let inner = ffi::strings_slice(
        column.inner(),
        start,
        stop.unwrap_or(0),
        stop.is_some(),
        stream_ref(&stream)?,
        resource_ref(&mr)?,
    )?;
    CuDFColumn::try_from_inner_on_stream(inner, execution_stream)
}

/// SQL `LIKE`: true where the string matches `pattern`, as a BOOL8 column. `%` matches any
/// run of characters, `_` one character; `escape` (empty, or one ASCII character) before
/// either matches it literally. NULL stays NULL. Errors if `column` isn't a strings column
/// or `escape` is longer than one byte. Waits for the GPU before returning.
pub fn like(column: &CuDFColumnView, pattern: &str, escape: &str) -> Result<CuDFColumn, CuDFError> {
    let execution_stream = column.execution_stream();
    // SAFETY: `execution_stream` outlives `stream`, which is used only during this call.
    let stream = unsafe { execution_stream.view()? };
    let mr = ffi::get_current_device_resource_ref();
    let inner = ffi::strings_like(
        column.inner(),
        pattern,
        escape,
        stream_ref(&stream)?,
        resource_ref(&mr)?,
    )?;
    CuDFColumn::try_from_inner_on_stream(inner, execution_stream)
}

/// Replaces every match of the regex `pattern` (cuDF's dialect, default flags: `.` doesn't
/// match a newline, `^`/`$` match only at the ends of the string) with `replacement`, where
/// `\1`..`\99` insert capture groups. Rows without a match are unchanged; NULL stays NULL.
/// Errors on an invalid pattern or a non-strings column. Waits for the GPU before returning.
pub fn replace_with_backrefs(
    column: &CuDFColumnView,
    pattern: &str,
    replacement: &str,
) -> Result<CuDFColumn, CuDFError> {
    let execution_stream = column.execution_stream();
    // SAFETY: `execution_stream` outlives `stream`, which is used only during this call.
    let stream = unsafe { execution_stream.view()? };
    let mr = ffi::get_current_device_resource_ref();
    let inner = ffi::strings_replace_with_backrefs(
        column.inner(),
        pattern,
        replacement,
        stream_ref(&stream)?,
        resource_ref(&mr)?,
    )?;
    CuDFColumn::try_from_inner_on_stream(inner, execution_stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use arrow::array::*;
    use std::sync::Arc;

    #[test]
    fn bytes_and_characters() -> Result<(), Box<dyn std::error::Error>> {
        let words = StringArray::from(vec![Some("abc"), Some(""), None, Some("é日😀")]);
        let column = Arc::new(CuDFColumn::try_from_arrow_host(&words)?).view();
        let bytes = Arc::new(count_bytes(&column)?).view().to_arrow_host()?;
        let chars = Arc::new(count_characters(&column)?)
            .view()
            .to_arrow_host()?;
        let as_vec = |a: &ArrayRef| {
            a.as_any()
                .downcast_ref::<Int32Array>()
                .unwrap()
                .iter()
                .collect::<Vec<_>>()
        };
        assert_eq!(as_vec(&bytes), vec![Some(3), Some(0), None, Some(9)]);
        assert_eq!(as_vec(&chars), vec![Some(3), Some(0), None, Some(3)]);
        let numbers = Arc::new(CuDFColumn::try_from_arrow_host(&Int32Array::from(vec![1]))?).view();
        assert!(count_bytes(&numbers).is_err());
        Ok(())
    }

    #[test]
    fn slices_count_characters() -> Result<(), Box<dyn std::error::Error>> {
        let words = StringArray::from(vec![
            Some("13-456"),
            Some("é日😀x"),
            None,
            Some(""),
            Some("a"),
        ]);
        let column = Arc::new(CuDFColumn::try_from_arrow_host(&words)?).view();
        let run = |start: i32, stop: Option<i32>| -> Result<Vec<Option<String>>, CuDFError> {
            let out = Arc::new(slice_strings(&column, start, stop)?)
                .view()
                .to_arrow_host()?;
            let strings = arrow::compute::cast(&out, &arrow::datatypes::DataType::Utf8)?;
            Ok(strings
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap()
                .iter()
                .map(|s| s.map(str::to_string))
                .collect())
        };
        let owned = |v: Vec<Option<&str>>| {
            v.into_iter()
                .map(|s| s.map(str::to_string))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            run(0, Some(2))?,
            owned(vec![Some("13"), Some("é日"), None, Some(""), Some("a")])
        );
        assert_eq!(
            run(2, None)?,
            owned(vec![Some("-456"), Some("😀x"), None, Some(""), Some("")])
        );
        assert_eq!(
            run(5, Some(9))?,
            owned(vec![Some("6"), Some(""), None, Some(""), Some("")])
        );
        Ok(())
    }

    #[test]
    fn like_patterns() -> Result<(), Box<dyn std::error::Error>> {
        let words = StringArray::from(vec![
            Some("www.google.com"),
            Some("Google"),
            None,
            Some(""),
            Some("a_b"),
            Some("axb"),
            Some("日本"),
        ]);
        let column = Arc::new(CuDFColumn::try_from_arrow_host(&words)?).view();
        let run = |pattern: &str, escape: &str| -> Result<Vec<Option<bool>>, CuDFError> {
            let out = Arc::new(like(&column, pattern, escape)?)
                .view()
                .to_arrow_host()?;
            Ok(out
                .as_any()
                .downcast_ref::<BooleanArray>()
                .unwrap()
                .iter()
                .collect())
        };
        let (t, f) = (Some(true), Some(false));
        assert_eq!(run("%google%", "")?, vec![t, f, None, f, f, f, f]);
        assert_eq!(run("a_b", "")?, vec![f, f, None, f, t, t, f]);
        assert_eq!(run("a\\_b", "\\")?, vec![f, f, None, f, t, f, f]);
        assert_eq!(run("_本", "")?, vec![f, f, None, f, f, f, t]);
        assert_eq!(run("%", "")?, vec![t, t, None, t, t, t, t]);
        assert!(like(&column, "%", "ab").is_err());
        Ok(())
    }

    #[test]
    fn replace_with_capture_groups() -> Result<(), Box<dyn std::error::Error>> {
        let urls = StringArray::from(vec![
            Some("https://www.example.com/a/b"),
            Some("http://example.org/"),
            Some("ftp://x/"),
            None,
            Some(""),
        ]);
        let column = Arc::new(CuDFColumn::try_from_arrow_host(&urls)?).view();
        let out = Arc::new(replace_with_backrefs(
            &column,
            r"^https?://(?:www\.)?([^/]+)/.*$",
            r"\1",
        )?)
        .view()
        .to_arrow_host()?;
        let out: Vec<_> = out
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap()
            .iter()
            .map(|s| s.map(str::to_owned))
            .collect();
        let expected = [
            Some("example.com"),
            Some("example.org"),
            Some("ftp://x/"),
            None,
            Some(""),
        ];
        assert_eq!(out, expected.map(|s| s.map(str::to_owned)));
        assert!(replace_with_backrefs(&column, "(", "").is_err());
        Ok(())
    }
}
