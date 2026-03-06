// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#pragma once

#include <string_view>
#include <type_traits>

namespace rms {
namespace internal {

// Argument wrappers
struct ProductArg { std::string_view val; };
struct DomainArg { std::string_view val; };
struct ReqNoArg { int val; };
struct MinVersionArg { std::string_view val; };

// A structure to hold the evaluated values at compile-time.
struct ReqData {
    std::string_view product_val;
    std::string_view domain_val;
    int req_no_val = -1;
    std::string_view min_version_val;

    constexpr void apply(ProductArg a) { product_val = a.val; }
    constexpr void apply(DomainArg a) { domain_val = a.val; }
    constexpr void apply(ReqNoArg a) { req_no_val = a.val; }
    constexpr void apply(MinVersionArg a) { min_version_val = a.val; }
};

// --- String Key Generator ---
//
// WHY WE USE A MACRO HERE:
// We want to give developers highly specific compile-time errors (e.g., "'product' must be
// a string" instead of a generic "parameter must be a string"). However, C++17 strictly
// requires the message inside a `static_assert` to be a hardcoded string literal. It cannot
// be a variable or a template parameter.
//
// HOW IT WORKS:
// By using a macro, the C++ Preprocessor writes the struct for us and uses standard C++
// String Literal Concatenation. When we pass "product" into the ParamName slot, the
// preprocessor outputs adjacent strings: "Error: '" "product" "' must..."
// The C++ compiler then automatically fuses them into a single, legal string literal.
//
// EXAMPLE EXPANSION (for ProductKey):
// struct ProductKey {
//     constexpr ProductArg operator=(std::string_view s) const { return {s}; }
//     template <typename T, typename std::enable_if_t<...>>
//     constexpr ProductArg operator=(T) const {
//         static_assert(false, "RMS Annotation Error: 'product' must be a string.");
//         return {"_ERR_"};
//     }
// };

#define RMS_DEFINE_STRING_KEY(KeyName, ArgType, ParamName) \
    struct KeyName { \
        constexpr ArgType operator=(std::string_view s) const { return {s}; } \
        \
        /* Trap: Hijack any type that is NOT a string and throw a clean error */ \
        template <typename T, typename std::enable_if_t< \
            !std::is_convertible_v<T, std::string_view>, int> = 0> \
        constexpr ArgType operator=(T) const { \
            static_assert(false, \
                          "RMS Annotation Error: '" ParamName "' must be a string."); \
            return {"_ERR_"}; \
        } \
    }

RMS_DEFINE_STRING_KEY(ProductKey, ProductArg, "product");
RMS_DEFINE_STRING_KEY(DomainKey, DomainArg, "domain");
RMS_DEFINE_STRING_KEY(MinVersionKey, MinVersionArg, "min_version");

struct ReqNoKey {
    constexpr ReqNoArg operator=(int i) const { return {i}; }

    template <typename T, typename std::enable_if_t<!std::is_integral_v<T>, int> = 0>
    constexpr ReqNoArg operator=(T) const {
        static_assert(false, "RMS Annotation Error: 'req_no' must be an integer.");
        return {0};
    }
};

template <typename... Args>
constexpr ReqData build_req_data(Args... args) {
    ReqData data{};
    (data.apply(args), ...);
    return data;
}

}
}


#define RMS_CONCAT_IMPL(x, y) x##y
#define RMS_CONCAT(x, y) RMS_CONCAT_IMPL(x, y)

#ifdef __COUNTER__
    #define RMS_UNIQUE_ID(prefix) RMS_CONCAT(prefix, __COUNTER__)
#else
    #define RMS_UNIQUE_ID(prefix) RMS_CONCAT(prefix, __LINE__)
#endif

// Annotates a test function with requirement traceability information.
// Usage:
// #include "rms_test_utils.h"
//
// RMS_TRACES_REQUIREMENT(product="P", domain="D", req_no=101, min_version="1.0")
// TEST(SomeTest, TestName) { ... }
#define RMS_TRACES_REQUIREMENT(...) \
    [[maybe_unused]] static const int RMS_UNIQUE_ID(rms_traces_) = []() { \
        constexpr ::rms::internal::ProductKey product{}; \
        constexpr ::rms::internal::DomainKey domain{}; \
        constexpr ::rms::internal::ReqNoKey req_no{}; \
        constexpr ::rms::internal::MinVersionKey min_version{}; \
        \
        constexpr auto data = ::rms::internal::build_req_data(__VA_ARGS__); \
        \
        static_assert(!data.product_val.empty(), \
                      "RMS Annotation Error: 'product' is missing or empty"); \
        static_assert(!data.domain_val.empty(), \
                      "RMS Annotation Error: 'domain' is missing or empty"); \
        static_assert(data.req_no_val >= 0, \
                      "RMS Annotation Error: 'req_no' is missing or negative"); \
        static_assert(!data.min_version_val.empty(), \
                      "RMS Annotation Error: 'min_version' is missing or empty"); \
        return 0; \
    }();
