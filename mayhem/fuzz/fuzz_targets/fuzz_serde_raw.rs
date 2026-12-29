#![no_main]
#[macro_use]
extern crate libfuzzer_sys;
extern crate concurrent_map;

use concurrent_map::ConcurrentMap;

// Feeds raw, untrusted bytes to the serde `Deserialize` impl. Malformed bincode
// is expected to return `Err`; on `Ok` the map must survive a round trip.
fuzz_target!(|data: &[u8]| {
    if let Ok(map) = bincode::deserialize::<ConcurrentMap<u64, u64, 4>>(data) {
        let serialized = bincode::serialize(&map).unwrap();
        let again: ConcurrentMap<u64, u64, 4> = bincode::deserialize(&serialized).unwrap();
        assert_eq!(map, again);
    }
});
