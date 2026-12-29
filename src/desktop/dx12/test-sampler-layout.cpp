#include "sampler_layout.h"
#include <cassert>
#include <cstdio>

int main() {
  using L = ani::SamplerLayout;
  // 298 input primitives plus the fallback table, distinct texture/CBV slots.
  auto identical = ani::samplerLayout(299, [](unsigned) { return 0u; });
  assert(identical.patterns.size() == 1 && identical.material.size() == 299);
  assert(identical.pages() == 1 && identical.descriptors(0) == 14);
  auto code = [](unsigned i) {
    unsigned m = i / 14, k = i % 14;
    return k == 0 ? m % 18 : (k == 1 ? m / 18 : 0u);
  };
  auto varied = ani::samplerLayout(300, code);
  assert(varied.patterns.size() == 300 && varied.pages() == 3);
  assert(varied.descriptors(0) == 2044 && varied.descriptors(2) == 112);
  for (unsigned m = 0; m < 300; ++m) {
    const unsigned p = varied.material[m], pg = L::page(p);
    assert(L::offset(p) + 14 <= varied.descriptors(pg));
    assert(varied.descriptors(pg) <= L::limit);
    for (unsigned k = 0; k < 14; ++k) assert(varied.patterns[p][k] == code(m*14+k));
  }
  auto authored = ani::samplerLayout(54, [](unsigned i) {return i / 14;});
  assert(authored.patterns.size() == 54);
  for(unsigned i=0;i<54;++i) assert(authored.patterns[authored.material[i]][0] == i);
  auto canon = ani::samplerLayout(2, [](unsigned i) {return i < 14 ? 9u : 54u;});
  assert(canon.patterns.size() == 1);
  std::puts("sampler layout: 299 repeated, 300 unique across three pages, canonical states PASS");
}
