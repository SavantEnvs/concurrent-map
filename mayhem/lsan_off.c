/* Linked first into every fuzz binary (via mayhem/build.sh's linker wrapper).
 * - __lsan_is_turned_off: build-time LeakSanitizer off-switch (ASan/UBSan stay on).
 * - anchor: a DWARF-3 CU placed first, because rustc's bundled ASan runtime carries DWARF 5. */
int __mayhem_dwarf3_anchor = 1;
int __lsan_is_turned_off(void) { return 1; }
