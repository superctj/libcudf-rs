//! String attributes.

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
}
