# Forecast of RC-33.75, written on 25 December 2026 before any answer was opened

The rule is `desc.md`, sha256 2a92a822aa0dbd381002c4435136b0feb914375c01aed655b2ded02ebb184f8a, stamped at 22:54:21 UTC. Its settings were opened after that, and `opened.log` holds every number that was shown. Still covered: every current, every number in the column "Pump BEP", every load in kW of the 23 plants, efficiency and power of CIRA's pump.

## Settings
- DOE's combined efficiency of pump and motor is 70%.
- NETL's allowances are 10% on flows and 21% on heads.
- CIRA's pump: 45 m³/h at 440 m, seven stages, 2 980 a minute.
- Power factors: 0.8356 (raw water and high lift), 0.8898 (Kabundi main), 0.67 (KCM).

## How the rule is read where it leaves something open
1. The high lift station prints its gauge as 140 "bar" beside a rated head of 130 m. It counts as 140 m of water.
2. A gauge pressure counts as the whole rise. No pressure before the pumps is printed as a number.
3. A group's total flow is shared among its pumps in proportion to their rated flows. Each pump has the efficiency of its own share of the flow at the head on its gauge.
4. The high lift station prints one current for each pump and three total flows for three sets of pumps. The same current counts in each set.
5. KCM's pumps 1 and 2 do not count in judgment 3. Pump 1 prints a pressure and no current, and the total flow of 410 m³/h is that of both or of one. Kabundi main, Kabundi booster and Kasompe print no total flow. That leaves six groups.
6. CIRA's speed lies a little above 2 900. It takes the constant of 2 900.
7. NETL's row of 270 m is "Ground Water Pumps", which the load names. The row of 50 m is "Filtered Water Pumps" (or "Raw Water Pumps") and has no load. The eight gas plants list no ground water pumps. In the eight plants with pulverized coal a turbine drives the feed pumps, so they have no load. That leaves 76 loads.
8. Every stream of feed water counts as a pump of its own, also where one pump gives water at two pressures.
9. Where even the slowest speed leaves a specific speed above 80, the slowest speed is taken all the same. This happens to the greatest cooling water pumps.
10. A pump with several loads or several pumps with one load are added up at the wires.

## What I expect
Free choice of speed and stages makes the first law nearly a law of flow alone: 84 to 85% for every pump but the smallest. If the makers' pumps differ at the same flow, the law cannot follow. The feed pumps of the gas plants lift 2 430 m, and seven stages for that are few: 54 to 57% is probably too low, and the loads there too high.

## The numbers
What follows was printed by `pumps76.py`, whose sha256 stands at the end.

judgment 1: best efficiency, FORL and rival, in 100
  raw 1-2            x2  676.0 m3/h  20.3 m:  85.03 at  241.7/min, 6 stage(s); rival  74.14
  high lift 1-4      x4  421.0 m3/h 130.0 m:  84.39 at 1450.0/min, 5 stage(s); rival  72.92
  high lift 5        x1  833.0 m3/h 126.0 m:  85.20 at 1450.0/min, 3 stage(s); rival  72.92
  Kabundi main 1-2   x2  450.0 m3/h  31.0 m:  84.50 at  483.3/min, 5 stage(s); rival  74.12
  Kabundi main 3-5   x3  691.2 m3/h  67.0 m:  85.01 at  725.0/min, 5 stage(s); rival  73.00
  Kabundi booster 1  x1  500.0 m3/h  65.0 m:  84.63 at  725.0/min, 6 stage(s); rival  73.26
  Kabundi booster 2  x1  350.0 m3/h  80.0 m:  83.91 at 1450.0/min, 4 stage(s); rival  73.39
  Kasompe 1-3        x3   54.0 m3/h  20.0 m:  77.19 at 1450.0/min, 3 stage(s); rival  79.18
judgment 5: CIRA 60.32 in 100; free choice 59.63 at (2900.0, 7, 62.857142857142854); rival 73.72
judgment 3: power at the wires, kW
  raw 1+2             59.28; rival    67.29; FORL's current for all    74.5 A at 550 V and 0.8356
  high lift 1+2+5    415.69; rival   474.53; FORL's current for all    87.0 A at 3300 V and 0.8356
  high lift 3+5      346.82; rival   399.35; FORL's current for all    72.6 A at 3300 V and 0.8356
  high lift 5        275.26; rival   320.35; FORL's current for all    57.6 A at 3300 V and 0.8356
  KCM 4+5            192.88; rival   222.12; FORL's current for all   302.2 A at 550 V and 0.67
  KCM 6+7            231.66; rival   267.93; FORL's current for all   363.0 A at 550 V and 0.67
judgment 4: 76 loads, kW
  B1A       condensate       179.9; rival     205.6; 2x 355 m3/h 74 m 84.0 (1450/min, 3)
  B1A       feed            4208.1; rival    4203.4; 2x 24 m3/h 17 m 72.3 (1450/min, 5), 2x 377 m3/h 1405 m 72.8 (2900/min, 7), 2x 58 m3/h 174 m 74.5 (2900/min, 7)
  B1A       ground           315.9; rival     339.6; 3x 130 m3/h 223 m 78.9 (2900/min, 7)
  B1A       circulating     3626.6; rival    4210.2; 2x 21818 m3/h 25 m 84.7 (242/min, 1)
  B1B       condensate       203.3; rival     233.4; 2x 403 m3/h 74 m 84.3 (1450/min, 3)
  B1B       feed            3283.7; rival    3085.4; 2x 90 m3/h 17 m 79.6 (725/min, 5), 2x 103 m3/h 174 m 78.0 (2900/min, 7), 2x 268 m3/h 1405 m 68.1 (2900/min, 7)
  B1B       ground           289.7; rival     317.3; 2x 183 m3/h 223 m 80.1 (2900/min, 6)
  B1B       circulating     4249.3; rival    4904.9; 2x 25418 m3/h 25 m 84.2 (242/min, 1)
  B4A       condensate       185.2; rival     211.9; 2x 366 m3/h 74 m 84.1 (1450/min, 3)
  B4A       feed            4187.1; rival    4177.5; 2x 49 m3/h 17 m 76.7 (725/min, 7), 2x 374 m3/h 1405 m 72.8 (2900/min, 7), 2x 59 m3/h 174 m 74.5 (2900/min, 7)
  B4A       ground           280.7; rival     306.9; 2x 177 m3/h 223 m 80.0 (2900/min, 6)
  B4A       circulating     3710.9; rival    4304.9; 2x 22309 m3/h 25 m 84.6 (242/min, 1)
  B4B       condensate       212.9; rival     244.7; 2x 423 m3/h 74 m 84.4 (725/min, 7)
  B4B       feed            4151.7; rival    4135.6; 2x 63 m3/h 17 m 78.0 (725/min, 6), 2x 372 m3/h 1405 m 72.7 (2900/min, 7), 2x 44 m3/h 174 m 71.8 (2900/min, 7)
  B4B       ground           323.3; rival     348.1; 3x 134 m3/h 223 m 79.0 (2900/min, 7)
  B4B       circulating     4373.1; rival    5041.7; 2x 26127 m3/h 25 m 84.1 (242/min, 1)
  B5A       condensate       194.5; rival     222.9; 2x 385 m3/h 74 m 84.2 (1450/min, 3)
  B5A       feed            3975.4; rival    3919.1; 2x 102 m3/h 17 m 80.2 (483/min, 7), 2x 346 m3/h 1405 m 71.7 (2900/min, 7), 2x 92 m3/h 174 m 77.5 (2900/min, 7)
  B5A       ground           256.9; rival     279.5; 2x 161 m3/h 223 m 79.7 (2900/min, 7)
  B5A       circulating     4078.5; rival    4715.4; 2x 24436 m3/h 25 m 84.3 (242/min, 1)
  B5B       condensate       205.7; rival     236.2; 2x 408 m3/h 74 m 84.3 (1450/min, 3)
  B5B       feed            3816.4; rival    3726.1; 2x 76 m3/h 17 m 78.9 (1450/min, 2), 2x 326 m3/h 1405 m 70.9 (2900/min, 7), 2x 111 m3/h 174 m 78.3 (2900/min, 7)
  B5B       ground           333.2; rival     359.5; 3x 138 m3/h 223 m 79.2 (2900/min, 7)
  B5B       circulating     4449.5; rival    5125.9; 2x 26564 m3/h 25 m 84.0 (242/min, 1)
  B5B-Q     condensate       175.2; rival     199.9; 2x 345 m3/h 74 m 84.0 (1450/min, 3)
  B5B-Q     feed            2733.9; rival    2420.6; 2x 136 m3/h 17 m 81.3 (483/min, 6), 2x 198 m3/h 1405 m 63.2 (2900/min, 7), 2x 176 m3/h 174 m 80.3 (1450/min, 7)
  B5B-Q     ground           251.9; rival     273.8; 2x 158 m3/h 223 m 79.6 (2900/min, 7)
  B5B-Q     circulating     4843.2; rival    5557.5; 2x 28800 m3/h 25 m 83.7 (242/min, 1)
  B11A      condensate       835.6; rival     975.4; 2x 758 m3/h 165 m 85.1 (1450/min, 4)
  B11A      ground           578.0; rival     625.2; 5x 144 m3/h 223 m 79.3 (2900/min, 7)
  B11A      circulating     5269.7; rival    6020.6; 2x 31200 m3/h 25 m 83.3 (242/min, 1)
  B11B.90   condensate       728.6; rival     849.1; 2x 660 m3/h 165 m 85.0 (1450/min, 5)
  B11B.90   ground           870.1; rival     961.5; 5x 221 m3/h 223 m 80.7 (2900/min, 5)
  B11B.90   circulating     9318.3; rival   10220.3; 2x 52964 m3/h 25 m 80.0 (242/min, 1)
  B11B.95   condensate       722.6; rival     842.0; 2x 655 m3/h 165 m 85.0 (1450/min, 5)
  B11B.95   ground           890.5; rival     985.2; 5x 227 m3/h 223 m 80.8 (2900/min, 5)
  B11B.95   circulating     9561.0; rival   10462.4; 2x 54218 m3/h 25 m 79.8 (242/min, 1)
  B12A      condensate       758.6; rival     884.1; 2x 687 m3/h 165 m 85.0 (1450/min, 5)
  B12A      ground           540.9; rival     582.6; 5x 134 m3/h 223 m 79.0 (2900/min, 7)
  B12A      circulating     4881.8; rival    5599.6; 2x 29018 m3/h 25 m 83.6 (242/min, 1)
  B12B.90   condensate       651.0; rival     757.8; 2x 589 m3/h 165 m 84.9 (1450/min, 5)
  B12B.90   ground           810.9; rival     892.8; 5x 206 m3/h 223 m 80.5 (2900/min, 6)
  B12B.90   circulating     8627.1; rival    9525.6; 2x 49364 m3/h 25 m 80.5 (242/min, 1)
  B12B.95   condensate       645.0; rival     750.8; 2x 584 m3/h 165 m 84.9 (1450/min, 5)
  B12B.95   ground           827.4; rival     911.8; 5x 210 m3/h 223 m 80.5 (2900/min, 5)
  B12B.95   circulating     8846.1; rival    9746.7; 2x 50509 m3/h 25 m 80.3 (242/min, 1)
  B31A      condensate       141.5; rival     164.3; 1x 639 m3/h 66 m 85.0 (725/min, 5)
  B31A      feed            6648.4; rival    5082.5; 2x 248 m3/h 2430 m 54.5 (2900/min, 7), 2x 129 m3/h 388 m 76.2 (2900/min, 7)
  B31A      circulating     2547.6; rival    2978.7; 2x 15436 m3/h 25 m 85.3 (242/min, 1)
  B31B.90   condensate       154.2; rival     179.0; 1x 619 m3/h 74 m 84.9 (725/min, 6)
  B31B.90   feed            6648.4; rival    5082.5; 2x 248 m3/h 2430 m 54.5 (2900/min, 7), 2x 129 m3/h 388 m 76.2 (2900/min, 7)
  B31B.90   circulating     3955.6; rival    4578.6; 2x 23727 m3/h 25 m 84.4 (242/min, 1)
  B31B.95   condensate       153.9; rival     178.7; 1x 617 m3/h 74 m 84.9 (725/min, 6)
  B31B.95   feed            6648.4; rival    5082.5; 2x 248 m3/h 2430 m 54.5 (2900/min, 7), 2x 129 m3/h 388 m 76.2 (2900/min, 7)
  B31B.95   circulating     3983.9; rival    4610.2; 2x 23891 m3/h 25 m 84.4 (242/min, 1)
  B32A      condensate       177.7; rival     207.3; 1x 806 m3/h 66 m 85.2 (483/min, 7)
  B32A      feed            7596.7; rival    6131.3; 2x 287 m3/h 2463 m 57.1 (2900/min, 7), 2x 210 m3/h 380 m 80.0 (2900/min, 7)
  B32A      circulating     3180.0; rival    3705.0; 2x 19200 m3/h 25 m 85.0 (242/min, 1)
  B32B.90   condensate       193.0; rival     225.1; 1x 778 m3/h 74 m 85.1 (725/min, 5)
  B32B.90   feed            7596.7; rival    6131.3; 2x 287 m3/h 2463 m 57.1 (2900/min, 7), 2x 210 m3/h 380 m 80.0 (2900/min, 7)
  B32B.90   circulating     5104.4; rival    5841.7; 2x 30273 m3/h 25 m 83.4 (242/min, 1)
  B32B.95   condensate       192.7; rival     224.8; 1x 777 m3/h 74 m 85.1 (725/min, 5)
  B32B.95   feed            7596.7; rival    6131.3; 2x 287 m3/h 2463 m 57.1 (2900/min, 7), 2x 210 m3/h 380 m 80.0 (2900/min, 7)
  B32B.95   circulating     5143.3; rival    5883.8; 2x 30491 m3/h 25 m 83.4 (242/min, 1)
  B11B.99   condensate       716.6; rival     835.0; 2x 649 m3/h 165 m 85.0 (1450/min, 5)
  B11B.99   ground           910.9; rival    1008.9; 5x 232 m3/h 223 m 80.8 (2900/min, 5)
  B11B.99   circulating     9826.0; rival   10725.5; 2x 55582 m3/h 25 m 79.6 (242/min, 1)
  B12B.99   condensate       633.2; rival     736.8; 2x 573 m3/h 165 m 84.9 (1450/min, 5)
  B12B.99   ground           847.8; rival     935.5; 5x 215 m3/h 223 m 80.6 (2900/min, 5)
  B12B.99   circulating     9097.5; rival    9999.3; 2x 51818 m3/h 25 m 80.1 (242/min, 1)
  B31B.97   condensate       153.7; rival     178.4; 1x 616 m3/h 74 m 84.9 (725/min, 6)
  B31B.97   feed            6648.4; rival    5082.5; 2x 248 m3/h 2430 m 54.5 (2900/min, 7), 2x 129 m3/h 388 m 76.2 (2900/min, 7)
  B31B.97   circulating     4002.8; rival    4631.2; 2x 24000 m3/h 25 m 84.4 (242/min, 1)
  B32B.97   condensate       192.3; rival     224.4; 1x 775 m3/h 74 m 85.1 (725/min, 5)
  B32B.97   feed            7596.7; rival    6131.3; 2x 287 m3/h 2463 m 57.1 (2900/min, 7), 2x 210 m3/h 380 m 80.0 (2900/min, 7)
  B32B.97   circulating     5172.4; rival    5915.4; 2x 30655 m3/h 25 m 83.4 (242/min, 1)
c6f6b8a9e51719e335aea6e8d31f275886ac91e14f3a45a3d0f7d7ed3005815c
