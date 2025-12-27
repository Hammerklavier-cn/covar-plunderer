cargo run --release --features avx512,jemalloc -- \
    --input-complex "file:testfiles/fid_and_iid_file1.tsv;fid-idx:0;iid-idx:1;col-str:Sex#dummy;col-str:Age;col-str:Weight;" \
    --input-complex "file:testfiles/fid_and_iid_file1.tsv;fid-idx:0;iid-idx:1;col-str:High Blood Pressure;" \
    --output-file output.tsv
