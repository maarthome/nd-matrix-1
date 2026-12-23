# programs/

Put `.ns4p` programs here. The plugin's `program` port steps through them: 0 = engine defaults,
1 = the first file, 2 = the second, and a MIDI Program Change picks the same way. Sub-folders
are scanned three levels deep and the order is the sorted path, so the numbering is stable.

When this folder holds no `.ns4p`, the per-machine folder is used instead:
`$NS4_PROGRAM_DIR`, else `~/.config/ns4/programs`.
