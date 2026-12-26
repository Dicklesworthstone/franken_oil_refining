# RC-33.77: what FORL says about 15 pumps of a crude and vacuum unit, written before their powers are read

Rule: `desc.md`, sha256 `54d7ba99013b9c3de900f277b65eaf408f8ca8bc04f27b26c1ee1ec3f1f293e8`, stamped at 01:51:10 UTC (DigiCert) and 01:51:11 UTC (FreeTSA) on 26 December 2026.
Law: `pumps_reference.py` of commit 6e059258b070861058d01a3f168835bd515e5d7b (RC-33.75), sha256 `12ea269e89aac5fa03d96ad8ea7ef8f2797a978cf3f3c33124d03a78eee74daf`, unchanged.
Script: `pumps78_forecast.py`, sha256 `793a065731ad65476bc11fbb3bad475168f36ea2fc5b8a1766e86aa165c1bba6`. Streams as read: `streams.tsv`, sha256 `c6e217f7e9148b8174fc2baa89fdd4d4bab83339758b7bce4557a15ab7057859`.

## The pumps, their streams and their powers
| Pump | Streams | kg/h | kg/m³ | bar before | bar behind | m³/h | m | efficiency % | kW from the wires | with 70% | digits seen |
|---|---|---|---|---|---|---|---|---|---|---|---|
| crude to the desalter | URAL → UR02 | 500000 | 858 | 1.00 | 25.20 | 582.8 | 287.6 | 84.5 | 482.7 | 559.6 | 3 |
| crude behind the desalter | UR18 → UR19 | 503292 | 768 | 4.00 | 30.50 | 655.3 | 351.9 | 84.2 | 596.6 | 689.1 | 3 |
| top pumparound | TP01 → TP02 | 499544 | 645 | 2.44 | 9.60 | 774.5 | 113.2 | 85.1 | 188.6 | 220.1 | 3 |
| middle pumparound | MP01 → MP02 | 472929 | 641 | 2.60 | 15.40 | 737.8 | 203.6 | 85.1 | 321.1 | 374.8 | 3 |
| bottom pumparound | BP01 → BP02 | 444887 | 653 | 2.79 | 10.30 | 681.3 | 117.3 | 85.0 | 174.4 | 203.0 | 3 |
| kerosene | KE02 → KE03 | 36500 | 617 | 2.76 | 16.30 | 59.2 | 223.8 | 72.9 | 32.6 | 31.8 | 2 |
| gas oil | AG02 → AG03 | 130108 | 679 | 2.94 | 18.10 | 191.6 | 227.7 | 80.3 | 105.4 | 115.3 | 3 |
| atmospheric residue | AR01 → AR03 | 248938 | 756 | 3.00 | 13.50 | 329.3 | 141.6 | 83.9 | 119.9 | 137.2 | 3 |
| unstabilized naphtha | TN01 → UN01 | 94285 | 681 | 2.00 | 14.70 | 138.5 | 190.2 | 79.2 | 65.1 | 69.8 | 3 |
| stabilizer's reflux | LG01 → LG02 | 26881 | 538 | 7.00 | 31.20 | 50.0 | 458.7 | 60.8 | 58.4 | 48.0 | 3 |
| light naphtha | LN01 → LN02 | 52702 | 644 | 1.40 | 17.80 | 81.8 | 259.7 | 75.1 | 52.6 | 53.3 | 2 |
| heavy naphtha | HN01 → HN02 | 60669 | 637 | 2.05 | 19.80 | 95.2 | 284.1 | 75.8 | 65.4 | 67.1 | 2 |
| light vacuum gas oil with its pumparound | LV02 → LV04+LR02 | 173659 | 770 | 0.11 | 22.60 | 225.5 | 297.8 | 80.8 | 181.9 | 201.3 | 3 |
| heavy vacuum gas oil with its pumparound | HV02 → HV04+HR02 | 490163 | 749 | 0.13 | 25.00 | 654.4 | 338.6 | 84.4 | 558.1 | 645.9 | 3 |
| vacuum residue | VR00 → VR02 | 148943 | 845 | 0.15 | 20.00 | 176.3 | 239.5 | 80.0 | 127.1 | 138.8 | 3 |

Sum over 15 pumps: 3130.1 kW, with 70% 3554.9 kW, with the constants for an index of 0,10 3318.1 kW.

"Digits seen" is how many digits the list prints for that power. The digits themselves were covered.

## How the pairs were found
- The stream table of document 3946 (lines 3498 to 4384) holds the flow, temperature, pressure and density of its streams. In each pair the flow is the same before and behind and the pressure rises. The temperature changes by at most 1.2 °C, except at the vacuum residue.
- Two pumps feed two streams each: LV04 and LR02, HV04 and HR02. Their flows add up to that of the stream before the pump.
- Vacuum residue: 112,943 kg/h leave the column at 368.5 °C (VR00), and 148,943 kg/h stand behind the pump at 352.6 °C (VR02). The difference is as much as the 36,000 kg/h of cooled residue in VR05B and VR05C, which I take to go back to the column's bottom. The pump lifts them all. The density is that of VR00, as the rule says. With VR02's 865 kg/m³ the power is about 2% lower.
- The drawings name many of the streams and only three pumps, so they cannot confirm a pair. Nothing that was read on them speaks against one.
- **Left out: the water pump of one desalter stage.** The table has no stream behind it. So 15 of the 16 pumps are told.

## What is known already, and what it decides
- The text says that the crude's first pump brings it to about 25 barg. The table has 25.20 bar. Whether the table's pressures count from the atmosphere is not said. It makes no difference to a rise.
- **Two misses are certain.** The list prints three digits for the unstabilized naphtha and for the stabilizer's reflux, so at least 100 kW. FORL says 65 and 58 kW: at least 35 and 42 in 100 too low. These two alone make a root mean square of 14 in 100 over the 15 pumps, where 15 are allowed. Judgment 1 can hold only if the other 13 are nearly right.
- DOE's 70% misses the same two by at least 30 and 52 in 100.
- FORL's law was too low at Zambia's meters and at the designed power plants. It will most likely be too low here too.

## Told beside it
The list calls its numbers provisional and names the column "electric power absorbed". If they turn out to be rated powers of motors, that would explain a miss and not mend it.
