# Synthetic session scale

From the repository root, set the bridge executable to an existing build that serves the sealed chat routes. The benchmark uses only Node built-ins.

~~~powershell
$env:PNEUMA_VERIFIED_BRIDGE = '<path to the local bridge executable>'
node spikes/local-http-api/node/bench/sessionScale.mjs
~~~

The defaults are `--sizes 8,64,256,512 --samples 3 --seconds 255`. Override them to run a smaller or longer trial. For example, `--sizes 8,64,256,512,768 --samples 3 --seconds 600` extends the same workload, subject to the bridge's ordinal limit and the storage stop. Output is newline-delimited JSON. Each completed size is printed immediately. An incomplete run prints the last completed size and the number of stored turns, then exits nonzero.

The script grows one disposable vault and one numbered synthetic session with `/record-turn`. For each target it repeats process restart and times spawn to the listening announcement and the first `/chat/session` call separately. It then times `/identity` and `/chat/session` on the running process. A fresh restart times the first checked `/chat/turn` request using the last position from before restart. Warm appends begin with the next ordinal and advance through the requested sample count. Each uses a freshly read position. The position fetch is outside the append timer; append includes the bridge's own recheck, capture and HTTP response. Timed HTTP calls include receiving and decoding JSON. Seeding and temporary storage sampling are outside those calls.

At each size, the script compares the identity version, exact last six text pairs with their captured IDs, ordinal and repeated read position. It checks refusal of the old position with the correct new ordinal, a wrong ordinal with the current position, and a position reused across sessions. It re-reads both sessions after refusal to verify that neither changed. The session holds no declarations.

One bridge process runs at a time against vault and key directories created under one unique system temporary directory. The Node client follows no redirects and accepts only the spawned listener's loopback address. The script samples logical file sizes every eight seeded turns and after each measured size and stops at 80 MB of sampled bytes. It removes that run's temporary directory after the child exits.

Cold here means a fresh bridge process over the same files. The OS file cache stays in place. The run measures sequential HTTP service with short synthetic turns and no provider, UI or declaration workload. Guard measurements are one observation per guard. The raw small samples support reporting medians and observed variation.

## Earlier local run with `chat-session/1`

The default run at source revision `da5ecd6` used Node `v26.14.0` on Windows and the supplied debug bridge. The executable digest is in the raw output. All requested sizes, exact replay checks and refusal checks passed. Peak sampled temporary size was 8,341,823 bytes.

Times are milliseconds. Read, identity, startup and warm append columns are medians of three calls. The first checked append is one call and excludes its startup.

| Prior turns | Restart to listen | First session read | Warm identity | Warm session read | First checked append | Warm checked append | Sampled bytes |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 8 | 95.2 | 112.7 | 35.5 | 91.5 | 148.9 | 143.5 | 778,748 |
| 64 | 159.6 | 309.6 | 85.5 | 217.4 | 349.8 | 271.4 | 4,787,613 |
| 256 | 486.1 | 1019.4 | 251.5 | 680.7 | 1036.5 | 739.9 | 6,306,591 |
| 512 | 806.0 | 2335.4 | 735.6 | 1584.1 | 2116.5 | 1360.6 | 8,341,823 |

<details>
<summary>Raw measurements</summary>

~~~jsonl
{"type":"setup","sizes":[8,64,256,512],"samples":3,"seconds":255,"node":"v26.14.0","platform":"win32","bridgeSha256":"8520525ff4d34fa35f713e2e44225c6a9fe98c59643672464f40eb8c6864206f","storageLimit":80000000}
{"type":"size","size":8,"seedMs":416.128,"coldStartupMs":[105.648,95.235,92.825],"coldReadMs":[112.974,101.452,112.747],"warmIdentityMs":[34.46,35.526,38.164],"warmReadMs":[91.537,89.583,103.003],"coldAppendStartupMs":92.084,"coldAppendMs":148.898,"warmAppendMs":[151.657,133.533,143.492],"guardTimesMs":{"staleMs":88.476,"wrongOrdinalMs":94.783,"otherSessionMs":72.456},"sampledBytes":778748}
{"type":"size","size":64,"seedMs":3084.536,"coldStartupMs":[205.666,153.307,159.627],"coldReadMs":[321.254,309.623,299.545],"warmIdentityMs":[80.416,85.508,89.246],"warmReadMs":[235.649,212.01,217.412],"coldAppendStartupMs":162.983,"coldAppendMs":349.831,"warmAppendMs":[269.65,271.373,277.098],"guardTimesMs":{"staleMs":207.618,"wrongOrdinalMs":210.51,"otherSessionMs":134.553},"sampledBytes":4787613}
{"type":"size","size":256,"seedMs":23341.321,"coldStartupMs":[486.056,1000.011,379.599],"coldReadMs":[1699.931,1019.396,956.718],"warmIdentityMs":[248.59,335.485,251.462],"warmReadMs":[680.701,749.52,649.251],"coldAppendStartupMs":408.31,"coldAppendMs":1036.541,"warmAppendMs":[916.617,739.897,716.744],"guardTimesMs":{"staleMs":725.105,"wrongOrdinalMs":655.564,"otherSessionMs":296.451},"sampledBytes":6306591}
{"type":"size","size":512,"seedMs":36329.684,"coldStartupMs":[1147.907,806.028,793.869],"coldReadMs":[2852.942,2298.946,2335.41],"warmIdentityMs":[670.778,735.591,752.204],"warmReadMs":[1557.184,1657.723,1584.13],"coldAppendStartupMs":788.473,"coldAppendMs":2116.488,"warmAppendMs":[1372.594,1360.583,1344.745],"guardTimesMs":{"staleMs":1238.246,"wrongOrdinalMs":1442.533,"otherSessionMs":557.349},"sampledBytes":8341823}
{"type":"complete","progress":512,"turns":516,"peakSampledBytes":8341823}
~~~

</details>

## Combined profile and history read with `chat-session/2`

The Windows debug bridge completed `--sizes 64,512,1024 --samples 3 --seconds 620` with the ordinal, position, replay and isolation checks above. Values below are medians in milliseconds. The separate identity call is a diagnostic. An ordinary warm manual chat now takes the checked profile from the session response. Append still verifies the current state again. These timings exclude inference. They are local samples on a shared machine, unsuitable for a release threshold or a before-and-after speed claim.

| Prior pairs | Restart to listen | First session read | Standalone identity | Warm session read | Warm checked append |
|---:|---:|---:|---:|---:|---:|
| 64 | 155.2 | 292.4 | 85.6 | 215.0 | 345.9 |
| 512 | 693.6 | 1849.4 | 473.6 | 1228.8 | 1371.1 |
| 1024 | 1221.8 | 3844.6 | 946.7 | 2343.5 | 3503.7 |

~~~jsonl
{"type":"setup","sizes":[64,512,1024],"samples":3,"seconds":620,"node":"v26.14.0","platform":"win32","bridgeSha256":"f66caea5644a40368f102602a74bb882febd02296404e4937144e23e225c3558","storageLimit":80000000}
{"type":"size","size":64,"seedMs":3132.991,"coldStartupMs":[144.856,159.058,155.16],"coldReadMs":[292.362,298.535,286.772],"warmIdentityMs":[79.279,85.627,95.141],"warmReadMs":[213.588,217.931,214.967],"coldAppendStartupMs":161.313,"coldAppendMs":351.595,"warmAppendMs":[315.597,491.905,345.913],"guardTimesMs":{"staleMs":254.002,"wrongOrdinalMs":252.32,"otherSessionMs":127.432},"sampledBytes":4812307}
{"type":"size","size":512,"seedMs":46031.932,"coldStartupMs":[678.072,693.635,698.514],"coldReadMs":[1869.83,1836.41,1849.448],"warmIdentityMs":[473.585,471.818,513.576],"warmReadMs":[1226.056,1228.777,1278.579],"coldAppendStartupMs":715.701,"coldAppendMs":2048.119,"warmAppendMs":[1371.137,1358.344,1399.412],"guardTimesMs":{"staleMs":1224.223,"wrongOrdinalMs":1208.774,"otherSessionMs":522.293},"sampledBytes":8374446}
{"type":"size","size":1024,"seedMs":106269.334,"coldStartupMs":[1274.256,1220.588,1221.763],"coldReadMs":[4101.509,3611.722,3844.618],"warmIdentityMs":[946.741,925.806,1141.691],"warmReadMs":[2343.478,2381.758,2327.87],"coldAppendStartupMs":1276.307,"coldAppendMs":3981.459,"warmAppendMs":[2555.067,3503.747,4008.296],"guardTimesMs":{"staleMs":2353.437,"wrongOrdinalMs":2538.179,"otherSessionMs":946.293},"sampledBytes":12665960}
{"type":"complete","progress":1024,"turns":1028,"peakSampledBytes":12665960}
~~~
