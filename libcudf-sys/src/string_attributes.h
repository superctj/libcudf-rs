#pragma once

#include <memory>

#include "column.h"
#include "memory_resource.h"
#include "stream.h"

namespace libcudf_bridge {
    /// Bytes in each string (UTF-8), as an INT32 column; NULL stays NULL.
    [[nodiscard]] std::unique_ptr<Column> strings_count_bytes(
        const ColumnView& input,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr);

    /// Characters (code points) in each string, as an INT32 column; NULL stays NULL.
    [[nodiscard]] std::unique_ptr<Column> strings_count_characters(
        const ColumnView& input,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr);

    /// Characters [start, stop) of each string (code points, from 0; no stop: to the
    /// end); NULL stays NULL.
    [[nodiscard]] std::unique_ptr<Column> strings_slice(
        const ColumnView& input,
        int32_t start,
        int32_t stop,
        bool has_stop,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr);
} // namespace libcudf_bridge
