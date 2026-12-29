#pragma once
#include <algorithm>
#include <array>
#include <map>
#include <vector>

namespace ani {
// SV sampler heap limit is 2048 on D3D12. Each material's 14-slot table must
// be contiguous on one page. Never tie sampler count to the number of SRVs.
struct SamplerLayout {
  static constexpr unsigned width = 14, limit = 2048, perPage = limit / width;
  using Pattern = std::array<unsigned char, width>;
  std::vector<Pattern> patterns;
  std::vector<unsigned> material;
  static unsigned page(unsigned pattern) { return pattern / perPage; }
  static unsigned offset(unsigned pattern) { return pattern % perPage * width; }
  unsigned pages() const { return (unsigned(patterns.size()) + perPage - 1) / perPage; }
  unsigned descriptors(unsigned p) const {
    return std::min(perPage, unsigned(patterns.size()) - p * perPage) * width;
  }
};
template <class SamplerAt>
SamplerLayout samplerLayout(unsigned n, SamplerAt at) {
  SamplerLayout out;
  std::map<SamplerLayout::Pattern, unsigned> unique;
  out.material.reserve(n);
  for (unsigned m = 0; m < n; ++m) {
    SamplerLayout::Pattern pat;
    for (unsigned k = 0; k < SamplerLayout::width; ++k) {
      unsigned raw = at(m * SamplerLayout::width + k);
      // 6 filter families x 9 wrap pairs; keep authored LOD-0 states
      // distinct from legacy mipmapped tables in the descriptor interner.
      pat[k] = static_cast<unsigned char>(raw < 54 ? raw : raw % 9 + 9);
    }
    auto result = unique.emplace(pat, unsigned(out.patterns.size()));
    if (result.second) out.patterns.push_back(pat);
    out.material.push_back(result.first->second);
  }
  return out;
}
} // namespace ani
