# Timing evidence · 596

## Original Windows executable

Three archived ordinary sessions matched the executable in the desktop shortcut by SHA-256. Each capture had one swap chain after matching the application and the process from the corresponding bathroom trace. The table uses positive PresentMon msBetweenPresents from time 10 s onwards. Percentiles use sorted index floor((n−1) × q). The rate is 1000 divided by mean interval. Dropped presents, pauses and transitions were not filtered out. The third trace includes exceptionally long gaps. These are submission intervals, not displayed FPS, steady traversal benchmarks or results of the portable build.

| Session | Intervals | p50 ms | p90 ms | p99 ms | Presents/s |
|---|---:|---:|---:|---:|---:|
| A | 6707 | 15.358 | 35.694 | 42.706 | 38.53 |
| B | 6524 | 14.756 | 35.643 | 38.700 | 37.50 |
| C | 689 | 14.900 | 27.841 | 1950.584 | 10.82 |

## Independent hidden replay

The following values come from the 596 control side of the later 611b comparison. The replay executable differs from the desktop executable. Each point uses settled holds, without the full presentation path. The cost column is the renderer measurement. These results cannot establish smooth motion, application FPS or GPU headroom.

| Case | Holds | Renderer p50 ms | Renderer p90 ms |
|---|---:|---:|---:|
| r50 | 24 | 4.45115 | 5.0848 |
| r235 | 24 | 4.2124 | 4.5484 |
| r366 | 24 | 4.7989999999999995 | 5.1584 |
| r410 | 24 | 4.6302 | 5.3534 |
| r523 | 24 | 4.82405 | 5.4647 |
| r858 | 24 | 4.3239 | 4.6431 |
| r859 | 24 | 4.75145 | 5.436 |
| r922 | 24 | 4.06385 | 4.9168 |
| r929 | 24 | 6.3487 | 6.6283 |
| r941 | 24 | 6.21205 | 6.943 |
| r945 | 24 | 6.3902 | 7.1184 |
| r957 | 24 | 6.4315999999999995 | 6.8836 |
| r961 | 24 | 6.27805 | 6.8599 |
| r969 | 24 | 6.5177 | 6.8558 |
| r1381 | 24 | 4.2447 | 4.8869 |
| r1666 | 24 | 5.5999 | 6.2227 |
| r1683 | 24 | 5.43295 | 6.1151 |
| r1736 | 24 | 5.61125 | 6.6128 |
