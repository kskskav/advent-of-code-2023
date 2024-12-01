for day N:
- <code>cp -r day-default/ day-N/</code>

for day N part i{1,2}:
- <code>cd day-N</code>
- copy inputs
- example input: <code>cargo test --bin part[i]</code>
- actual input: <code>cargo run --bin part[i]</code>