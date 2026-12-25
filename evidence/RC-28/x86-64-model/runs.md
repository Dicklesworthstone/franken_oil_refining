# The three runs on x86-64 side by side

## Refinery-years per core-hour, measured

| | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 57.9 | 60.3 | 58.6 |
| 180 components, 14 + 6 units, 60 tanks, month 1 | 42.3 | 43.4 | 43.1 |
| 180 components, 14 + 6 units, 60 tanks, month 12 | 40.7 | 42.5 | 43.1 |
| 180 components, 31 + 6 units, 60 tanks, month 1 | 27.9 | 28.3 | 27.4 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 28.9 | 28.8 | 28.5 |

## An hour, sum of work: measured over predicted

| | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 1.019 | 0.996 | 0.974 |
| 180 components, 14 + 6 units, 60 tanks, month 1 | 1.031 | 1.025 | 0.973 |
| 180 components, 14 + 6 units, 60 tanks, month 12 | 1.072 | 1.046 **outside** | 0.971 |
| 180 components, 31 + 6 units, 60 tanks, month 1 | 1.003 | 1.019 | 0.983 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 0.992 | 1.016 | 0.959 |
| interval, a factor either way | 1.132 | 1.039 | 1.059 |
| largest miss among the fitted plants | 1.087 | 1.057 | 1.044 |
| larger plants outside, of 5 | 0 | 1 | 0 |

## An hour, product of powers: measured over predicted

| | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 1.203 **outside** | 1.191 **outside** | 1.144 **outside** |
| 180 components, 14 + 6 units, 60 tanks, month 1 | 1.346 **outside** | 1.324 **outside** | 1.243 **outside** |
| 180 components, 14 + 6 units, 60 tanks, month 12 | 1.401 **outside** | 1.400 **outside** | 1.257 **outside** |
| 180 components, 31 + 6 units, 60 tanks, month 1 | 1.679 **outside** | 1.686 **outside** | 1.584 **outside** |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 1.540 **outside** | 1.620 **outside** | 1.454 **outside** |
| interval, a factor either way | 1.115 | 1.097 | 1.092 |
| largest miss among the fitted plants | 1.117 | 1.114 | 1.119 |
| larger plants outside, of 5 | 5 | 5 | 5 |

## A checkpoint, saved and brought back once, sum of work: measured over predicted

| | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 1.026 | 0.998 | 0.989 |
| 180 components, 14 + 6 units, 60 tanks, month 1 | 1.006 | 0.998 | 1.029 |
| 180 components, 14 + 6 units, 60 tanks, month 12 | 1.035 | 1.000 | 1.018 |
| 180 components, 31 + 6 units, 60 tanks, month 1 | 0.947 | 0.988 | 1.045 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 1.007 | 1.032 | 1.024 |
| interval, a factor either way | 1.301 | 1.035 | 1.220 |
| largest miss among the fitted plants | 1.101 | 1.034 | 1.259 |
| larger plants outside, of 5 | 0 | 0 | 0 |

## A checkpoint, saved and brought back once, product of powers: measured over predicted

| | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| 150 components, 12 + 5 units, 52 tanks, month 6 | 0.963 | 1.010 | 0.986 |
| 180 components, 14 + 6 units, 60 tanks, month 1 | 1.032 | 1.030 | 1.039 |
| 180 components, 14 + 6 units, 60 tanks, month 12 | 0.928 | 1.028 | 1.023 |
| 180 components, 31 + 6 units, 60 tanks, month 1 | 0.954 | 1.008 | 1.032 |
| 220 components, 18 + 8 units, 75 tanks, month 9 | 0.899 | 1.096 **outside** | 1.045 |
| interval, a factor either way | 1.303 | 1.033 | 1.206 |
| largest miss among the fitted plants | 1.052 | 1.037 | 1.264 |
| larger plants outside, of 5 | 0 | 1 | 0 |
