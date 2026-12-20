#pragma once

#include <memory>

#include "rust/cxx.h"
#include "column.h"
#include "memory_resource.h"
#include "stream.h"

namespace libcudf_bridge {
    /// SQL LIKE: a BOOL8 column, true where the string matches `pattern` (`%` any run of
    /// characters, `_` one character, `escape` (0 or 1 ASCII byte) before either to match it
    /// literally). NULL stays NULL. Synchronizes `stream` before returning, because cuDF
    /// reads `pattern` asynchronously.
    [[nodiscard]] std::unique_ptr<Column> strings_like(
        const ColumnView& input,
        rust::Str pattern,
        rust::Str escape,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr);
} // namespace libcudf_bridge
