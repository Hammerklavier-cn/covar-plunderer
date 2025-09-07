# covar-plunderer

Fetch and assemble sources into a covariant file (for plink, SKAT, etc.).

## Usage

### `--input-file` syntax

The `--input-file` parameter accepts multiple files and operations separated by double semicolons (`;;`)
or each following an `--input-file` parameter. The syntax is as follows:

<!--```regex
^file:(?P<input_file>[^\t\n:;#]+);(?:no-header;)?((?P<fid>fid-idx:\d+|fid-str:[^\t\n:;#]+|no-fid);)?((?P<iid>iid-idx:\d+|iid-str:[^\t\n:;#]+);)?(?P<selections>((col-idx:\d+|col-str:[^\t\n:;#]+)(?:#dummy)?(#alias:[^\t\n:;#]+)?;)+|all-cols(?:#dummy)?;)(?P<exclusions>((exclude-col-idx:\d+|exclude-col-str:[^\t\n:;#]+);)+)?$

# to be more explicit:
^file:(?P<input_file>[^\t\n:;#]+);
(?:no-header;)?((?P<fid>fid-idx:\d+|fid-str:[^\t\n:;#]+|no-fid);)?
((?P<iid>iid-idx:\d+|iid-str:[^\t\n:;#]+);)?
(?P<selections>((col-idx:\d+|col-str:[^\t\n:;#]+)(?:#dummy)?(#alias:[^\t\n:;#]+)?;)+|all-cols(?:#dummy)?;)
(?P<exclusions>((exclude-col-idx:\d+|exclude-col-str:[^\t\n:;#]+);)+)?$
```-->

- _file:<file_path>(#no-header);_: The path to the input file. This should always be at
  the beginning of the statement. Add the `#no-header` flag if the file has no header line.
- _fid-idx:<fid_idx>|fid-str:<fid_str>|no-fid;_: The FID column index or string. If it is not
  specified, the behavior is equivalent to `fid-idx:0;`.
- _iid-idx:<iid_idx>|iid-str:<iid_str>;_: The IID column index or string. If it is not specified,
  the behavior is equivalent to `iid-idx:0;` if `fid` is also missing, or otherwise `iid-idx=1;`.
- _col-idx:<col_idx>(#dummy)(#alias:<alias_str>)|col-str:<col_str>(#dummy)(#alias:<alias_str>);_:
  The column index or string. If it is not specified, the behavior is equivalent to `all-cols;`.
  It should not be used with `all-cols`. Add the `#dummy` flag if you want to convert the column
  to dummy variables. Add the `#alias` flag if you want to rename the column.
- _all-cols(#dummy);_: Select all columns. This should not be used with either `col-idx` or `col-str`.
  Add the `#dummy` flag if you want to convert all columns to dummy variables.
- _exclude-col-idx:<col_idx>|exclude-col-str:<col_str>;_: Exclude the column index or string.

Note that the last semicolon is _required_. If the file has no header line, you cannot select any columns by a string. If a
column is both selected and excluded, the selected column will be excluded.

Examples:

- `file:my-table.csv;no-fid;all-cols;`: Header line is present; FID is missing; IID default to index 0; select all columns.
