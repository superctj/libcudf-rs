#pragma once

#include <memory>

#include "column.h"
#include "memory_resource.h"
#include "stream.h"

namespace libcudf_bridge {
    /// Row i is lhs[i] where mask[i] is true (valid and true), else rhs[i]: a NULL mask value
    /// picks rhs. lhs and rhs have the same type and length as mask.
    [[nodiscard]] std::unique_ptr<Column> copy_if_else(
        const ColumnView& lhs,
        const ColumnView& rhs,
        const ColumnView& mask,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr);
} // namespace libcudf_bridge
