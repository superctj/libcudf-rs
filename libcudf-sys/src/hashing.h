#pragma once

#include <cstdint>
#include <memory>

#include "column.h"
#include "memory_resource.h"
#include "stream.h"
#include "table.h"

namespace libcudf_bridge {
    /// MurmurHash3 (32-bit) of each row of `input`, as a UINT32 column.
    [[nodiscard]] std::unique_ptr<Column> murmurhash3_x86_32(
        const TableView& input,
        uint32_t seed,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr);
} // namespace libcudf_bridge
