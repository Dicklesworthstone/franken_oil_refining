# RC-60: the refinery makes sulfur of its acid gases

Recorded on commit `8e7f7a8e2ce8bf93d8a21133d1bf2a6083793684` on x86-64 Linux, and on aarch64 macOS where a file says so. `lane=synthetic gate_eligible=false`.

| Criterion | Where it is shown |
|---|---|
| Every element and heat balance over the plant and at the site's border, 24 hours, by a program without FORL | `day.jsonl`, 37 checks |
| The second calculation agrees, for the plant alone and for the whole gas system | `second.txt`; `test_own_gas.txt`; the limits stand in `docs/twin.md` |
| No hydrogen sulfide leaves unburnt, and the tests fail without the plant | `test_own_gas.txt`, `test_sulfur.txt` |
| The comparison with the measured plant is told with its miss, and that it was not blind | `docs/twin.md`, "The sulfur plant" |

- **Not blind.** The plant's measured temperatures had stood in FORL's own table of figures since RC-33.5. I called the comparison blind at first, and that was wrong. The rule as it was stamped, with moist air, missed its limit of 65 K by one. With dry air, which the paper prints, the furnace is 59 K too cold and the first bed 2 K.
- **Day and year have new digests** (`bytes.txt`), because the plant's steam goes to the turbine and its heaters take some.
- **Not here:** a unit for the tail gas, sizes of vessels, ammonia.
