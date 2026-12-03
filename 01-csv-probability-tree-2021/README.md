# CSV probability tree (2021)

A small interactive Python script that reads a CSV file with **pandas** and builds a
nested **frequency / probability tree** over a list of columns chosen by the user.

For the first column it counts every distinct value and its share of the rows; then,
for each of those values, it recurses on the next column restricted to the matching
rows, and so on. The result is a nested dictionary of the form

```text
{ value_of_col1: { "nb": count, "percentage": share,
                   col2: { value_of_col2: { "nb": ..., "percentage": ..., ... } } } }
```

i.e. the empirical conditional distributions P(col2 | col1), P(col3 | col1, col2), ...

- **Language:** Python 3, pandas
- **File:** [`auto_read_csv.py`](auto_read_csv.py)
- **Date:** November 2021 (single commit)

## Usage

```bash
pip install pandas
python auto_read_csv.py
# csv path : data.csv
# csv sep  : ;
# column to read : <column name>   (repeat, type "end" to stop)
```

> Early piece of code, kept as-is for history. Note that `main()` passes the function
> `get_column_list` instead of calling it, so the script needs a one-character fix
> (`get_column_list(df)`) before it runs end to end.
