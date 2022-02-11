# README #

## Requirements

Progress: 
```
[====================================]
```

1. ☑ Queries are a subset of the ANSI SQL Standard.
2. ☑ The database can be initialized.
    1. ☑ Provide the relation's name.
    2. ☑ Provide authorized users.
3. ☑ The database uses data definitions (SDL).
    1. ☑ Relation names.
    2. ☑ Creation date.
    3. ☑ Updated date.
    4. ☒ Number of fields in the relation.
    5. ☑ Primary keys.
    6. ☑ Create tables.
    7. ☑ Delete tables.
    8. ☑ Modify tables.
4. ☑ Fields
    1. ☑ Field names.
    2. ☑ Field data types (Integer + Char)
    3. ☑ Field length in bytes.
    4. ☒ Field starting position.
    5. ☒ Whether the field is part of the file. 
    6. ☑ Alter field type.
5. ☑ The database supports manipulation (DDL).
    1. ☑ Insert tuples.
    2. ☑ Delete tuples.
    3. ☑ Update tuples.
    4. ☑ Read tuples.
    5. ☑ Enforce keys.
    6. ☑ Retrieve tuples
    7. ☑ Refer to columns with table-name ("table.column").
    8. ☑ Relational Algebra: Select.
    9. ☑ Relational Algebra: Project.
    10. ☑ Relational Algebra: Union.
    11. ☑ Relational Algebra: Intersect.
    12. ☑ Relational Algebra: Difference.
    13. ☑ Relational Algebra: Cartesian product.
    14. ☑ Relational Algebra: Inner join.
    15. ☑ Relational Algebra: Left join.
    16. ☑ Relational Algebra: Right join.
    17. ☑ Relational Algebra: Outer join.
    18. ☑ Relational Algebra: Comparison operators.
    19. ☑ Relational Algebra: Boolean operators.
6. ☑ The database stores content to disk.
    1. ☑ Database metadata.
    2. ☑ Table metadata.
    3. ☑ Tuple data.
    4. ☑ Index data.

## Default settings

The default user is `dbuser` and the default password is `dbpass`. These can be changed using
`ALTER ROLE dbuser RENAME TO <newuser>;` and `ALTER ROLE dbuser PASSWORD <newpass>;` respectively.

The default data directory is `$PWD/data`. This can be altered at runtime using the environment
variable `DB_DATA_ROOT`.

## File Storage

All file-paths are written relative to the DBMS data-root.

| File                        | Description                                                                                             |
|-----------------------------|---------------------------------------------------------------------------------------------------------|
| `/db.index`                 | Serialized index for the list of databases. This contains both the database-counter and the index.      |
| `/role.index`               | Serialized index for the list of roles. This contains both the role-counter and the index.              |
| `/${db}/*`                  | Folder containing the files for the database with the index `${db}`.                                    |
| `/${db}/db.meta`            | Serialized database metadata.                                                                           |
| `/${db}/table.index`        | Serialized index for the database's list of tables. This contains both the table-counter and the index. |
| `/${db}/${tb}/*`            | Folder containing the files for the database with the index `${tb}`.                                    |
| `/${db}/${tb}/table.meta`   | Serialized table metadata.                                                                              |
| `/${db}/${tb}/record.data`  | Data file where table records are stored.                                                               |
| `/${db}/${tb}/record.index` | Serialized index for the list of records.                                                               |

### Role Storage Strategy

This DBMS stores roles in the `role.index`, since the roles are relatively small compared to
the other data-types. This index uses the role-names as the key, which allows for quick lookups
and renames (although these are not necessarily common actions).

### Authorization Storage Strategy

Authorization to access or manipulate content is atomized and stored within "permissions" files.
Files named `db.perm` indicate the permissions for a user to interact with databases. The files
named `role.perm` indicate the permissions for a user to interact with other roles. The files
named `table.perm` indicate the permissions for a user to interact with tables. The files named
`record.perm` indicate the permissions for a user to interact with tuples within tables.

These permissions are atomized, so users may be granted global permissions across all roles,
databases, tables, and record. They may also be granted local database permissions, which may
include table and record permissions within a particular database. Permissions may also be
granted on a table-by-table basis, but are limited to only table-manipulation and record
manipulation. No per-record access control is supported.

These files are indexed by the unique User ID that is generated for each user, and bit-flags
that indicate what CRUD operations are available for that user.

### Database Storage Strategy

This DBMS stores databases in separate directories, which are then indexed in `db.index` using
the database's name as a key. This is an optimization that allows for quick lookups and renaming;
names are centrally stored in the base data-root directory, so directory traversal is not necessary.

### Table Storage Strategy

This DBMS stores tables in separate directories, which are then indexed by `table.index` using the
table's name as a key. The metadata for each relation (stored in a file named `table.meta`) contain
the table's created-at date and updated-at date, as well as the name, type, size, and order of the
table's attributes.

7.   Any other kind of information related to database metadata.
8.   Names of authorized users

### Record Storage Strategy

This DBMS stores record data in `record.data`. Record insertions are done at the end of the file,
and tracked by `record.index`. The main update-strategy is to perform an insertion, and then update
the index in `record.index` so that it points to the newly inserted data. This is a performance
optimization that improves insertion and update speeds, but consumes more disk space. This also
allows for variable-length records and unordered indexes.

This DBMS serializes the record's Primary Key as the records' index, if one is defined. If no such
Primary Key is defined, then the uniquely-assigned record-counter is used instead. This ensures
that every record is always uniquely identifiable _within_ the DBMS, even if they are not uniquely
identifiable by the user.

Note that any non-scalar type is assumed to be a variable-length data-type. That is, values of the
`INTEGER` type are assumed to be 64-bit signed integers and will always take up 64-bits; but values
of the type `CHAR(n)` are implemented such that they may consume between `8` and `8 + n` bytes when
written to the storage medium. This does technically mean that the `CHAR` type is an alias for what
is more commonly known as `VARCHAR`.

## Supported Language Features

### Database Initialization

A default database is initialized on the application's first execution. New databases can be
created using the command:

```sql
CREATE DATABASE dbname;
```

To create a database, you must be either a superuser or have the `CREATEDB` permission.

#### Parameters

- `dbname` indicates the name of the database to create. If a database with the given name
  already exists, then an error message will be returned and no action will be taken.

### Create Tables

The `CREATE TABLE` command is used to create new relations within a database.

```sql
CREATE TABLE tab_name (col_name DATA_TYPE [, col_name DATA_TYPE, ...]);

CREATE TABLE tab_name(col_name DATA_TYPE [, ...] [, PRIMARY KEY (col_name [, col_name, ...] ) ] );

CREATE TABLE dbname.tab_name(col_name DATA_TYPE, ...);
```

To create a table, you must either be a superuser or have the `CREATETABLE` permission
within the database that will host the table.

#### Parameters

- `tab_name` indicates the name of the relation. If another relation within the given
  database already exists, then an error will be thrown and the command will be discarded.
- `col_name` indicates the name of a relation's attribute. If two attributes within the
  table have the same name, then an error will be thrown and the command will be discarded.
  At least one column must be defined, or else an error will be thrown.
- `DATA_TYPE` indicates the data-type that the associated attribute contains. This may be
  either `INTEGER` or `CHAR(n)`.
- `PRIMARY KEY (...)` indicates which columns are part of the primary key. These fields
  may not contain `NULL` values, and each set of values must be unique. This parameter
  is optional.
- `dbname` is an optional parameter that allows users to create tables in other databases.

### Alter Tables

To alter the structure of a table, the `ALTER TABLE` command should be used.

```sql
-- Use the database name
ALTER TABLE dbname.tab_name ...;

-- Rename the table
ALTER TABLE tab_name RENAME TO new_name;

-- Add a column
ALTER TABLE tab_name ADD COLUMN col_name DATA_TYPE;

-- Rename a column
ALTER TABLE tab_name RENAME COLUMN col_name TO new_col_name;

-- Change a column's data-type
ALTER TABLE tab_name ALTER COLUMN col_name TYPE DATA_TYPE;

-- Remove a column from the relation
ALTER TABLE tab_name DROP COLUMN col_name;

-- Add a primary key (if a primary key is already defined, this throws an error)
ALTER TABLE tab_name ADD PRIMARY KEY (col_name, ...);

-- Drop the primary key from the table
ALTER TABLE tab_name DROP PRIMARY KEY;
```

You must have the `UPDATETABLE` permission to make modifications to the table's structure.

#### Parameters

- `tab_name` indicates the name of the table to modify. If the table does not exist, then
  an error will be thrown.
- `new_name` indicates the new name for the renamed table. If a table with that name already
  exists, then an error will be thrown.
- `col_name` indicates the name of the column to rename, add, or drop. The column must exist
  for the `RENAME`, `DROP` and `ALTER` sub-commands to work.
- `new_col_name` indicates the name to assign to the renamed column. If the old column name
  does not exist, or the new column name is a duplicate, then this will throw an error.

### Delete Tables

To remove a table from a database, the `DROP TABLE` command should be used.

```sql
DROP TABLE tab_name;

DROP TABLE dbname.tab_name;
```

You must have the `DELETETABLE` permission to remove tables from the database.

### Parameters

- `tab_name` indicates the name of the table to remove from the database.
- `dbname` is an optional parameter that allows tables to be removed from other databases.

### Create Records

To insert records into a table, the `INSERT INTO` command should be used. Note that the
primary keys must be unique, and any conflicts will result in an error being thrown.

```sql
INSERT INTO tab_name VALUES (val, ...);

INSERT INTO dbname.tab_name VALUES (val, ...);
```

You must have the `CREATERECORD` permission to add records to a table.

#### Parameters

- `tab_name` indicates the name of the table that records will be inserted into.
- `dbname` is an optional parameter that allows insertions to be done into other databases.
- `val` indicates the position that values may be inserted into the table. Note that
  the database currently only supports full-tuples to be inserted in the order that
  they are defined in the table's metadata.

### Read Records

To read records from a table, the `SELECT` command should be used.

```sql
SELECT (* | col_name [, ...]) FROM tab_name;

SELECT ... FROM dbname.tab_name;

SELECT ... FROM tab_name CROSS JOIN rhs_table;

SELECT ... FROM tab_name (LEFT | RIGHT | INNER | OUTER) JOIN rhs_table ON col_a = col_b;

SELECT ... FROM tab_name [...] WHERE criteria;

SELECT ... UNION SELECT ...;

SELECT ... DIFFERENCE SELECT ...;

SELECT ... INTERSECT SELECT ...;
```

#### Parameters

- `tab_name` indicates the name of the table that will be read.
- `dbname` allows tables to be read from other databases.
- `col_name` allows specific columns to be selected for reading. Alternatively, the `*`
  token may be used to read all columns. Where convenient, these may be prefixed with
  the table's name. If no such column exists, then a `NULL` value will be returned.
- `rhs_table` indicates that the name of another table that is being joined as part of
  the query. Note that these may also be prefixed with database names.
- `col_a = col_b` indicates the condition for joining tables.
- `criteria` indicates the conditional criteria for filtering results.

#### Conditional Criteria

When filtering results, criteria may be applied according to the following rules:

1. Simple arithmetic operators may be used against constant values or against
   attribute values: `>` (more than), `<` (less than), `=` (equal to), `<>` (not equal to),
   `>=` (greater than or equal to), `<=` (less than or equal to).
2. Boolean operators may be used to group comparisons together:
   1. `(A OR B)` indicates that one or both of `A` and `B` must be `true`.
   2. `(A AND B)` indicates that both `A` and `B` must be `true`.
   3. `NOT (A)` indicates that the value of `A` must be `false`.
3. Null operators `IS [NOT] NULL` checks whether a value is null.

### Update Records

### Delete Records
