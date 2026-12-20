#pragma once

#include <memory>

#include "column.h"
#include "memory_resource.h"
#include "stream.h"

namespace libcudf_bridge {
    /// A column split into its distinct values and, per row, the position of its value.
    struct DictionaryParts {
        /// The distinct non-NULL values, sorted.
        std::unique_ptr<cudf::column> keys;
        /// INT32, one per row: the row's position in `keys`; `keys.size()` (out of bounds)
        /// for a NULL row, so a gather that nullifies out-of-bounds rows gives NULL there.
        std::unique_ptr<cudf::column> indices;
    };

    /// Dictionary-encodes `input` (cudf::dictionary::encode).
    [[nodiscard]] std::unique_ptr<DictionaryParts> dictionary_encode(
        const ColumnView& input,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr);

    /// Moves the keys out of `parts` (once; a second call throws).
    [[nodiscard]] std::unique_ptr<Column> dictionary_take_keys(DictionaryParts& parts);

    /// Moves the indices out of `parts` (once; a second call throws).
    [[nodiscard]] std::unique_ptr<Column> dictionary_take_indices(DictionaryParts& parts);
} // namespace libcudf_bridge
