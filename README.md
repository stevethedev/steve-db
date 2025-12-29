# README #

## Quick Start

```shell
cargo run
```

```sql
CREATE DATABASE example;
.u example
CREATE TABLE person (id INTEGER, name CHAR(20), fav_color INTEGER, PRIMARY KEY (id));
CREATE TABLE color (id INTEGER, name CHAR(20), PRIMARY KEY (id));
INSERT INTO color VALUES (1, 'Red');
INSERT INTO color VALUES (2, 'Green');
INSERT INTO color VALUES (3, 'Blue');
INSERT INTO person VALUES (1, 'Alice', 1);
INSERT INTO person VALUES (2, 'Bob', 2);
INSERT INTO person VALUES (3, 'Charlie', 3);
SELECT person.name, color.name FROM person INNER JOIN color ON person.fav_color = color.id;
```

## Requirements

1. ☑ Queries are a subset of the ANSI SQL Standard.
2. ☑ The database can be initialized.
    1. ☑ Provide the relation's name.
    2. ☑ Provide authorized users.
3. ☑ The database uses data definitions (SDL).
    1. ☑ Relation names.
    2. ☑ Creation date.
    3. ☑ Updated date.
    4. ☒ Number of fields in the relation (stored, but not explicitly shown to user).
    5. ☑ Primary keys.
    6. ☑ Create tables.
    7. ☑ Delete tables.
    8. ☑ Modify tables.
4. ☑ Fields
    1. ☑ Field names.
    2. ☑ Field data types (Integer + Char)
    3. ☑ Field length in bytes.
    4. ☒ Field starting position (calculated, but not explicitly shown to the user).
    5. ☒ Whether the field is part of the file (calculated, but not explicitly shown to the user).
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

## Building the application

This project is built using Rust 1.58, which can be installed using [RustUp](https://rustup.rs/).
To the greatest extent practical, this project has been built to support both Windows 10 and Ubuntu,
and to minimize the effort to install, build, and run the software. This has forced some design
decisions that may not otherwise have been made&mdash;chiefly around dependencies and configuration.
This section will explain how to build the application, as well as explain the design choices that
were made for the sake of simplicity, and the consequences of those choices.

### Dependencies

Building this project should only require the Rust compiler and the Cargo command-line utility that
is bundled with it. Clippy was used for quality-control, but is not strictly necessary for compilation.

1. [rpassword](https://github.com/conradkleinespel/rpassword) (Apache-2.0 License) is a utility
   library that allows the REPL to request passwords without printing them to the terminal. This
   is an important part of any password-protected application's security.

2. [chrono](https://github.com/chronotope/chrono) (MIT License) is a utility library that specializes
   in date/time manipulation. Rust's built-in date/time support is extremely minimal and lacks any
   standard utilities for extracting dates and times from numerical timestamps. The chrono library
   is used to convert numerical timestamps into human-friendly formats.

3. [rust-argon2](https://github.com/sru-systems/rust-argon2) (MIT License) is a cryptographic library
   that manages password hashing and checking. This is not a validated library, but it was selected
   because it was written in Rust (and can, therefore, is easily compiled).

4. [rand_chacha](https://github.com/rust-random/rand/tree/master/rand_chacha) (MIT License) is
   a cryptographically secure random number generator written in Rust. It is used to generate
   salts for passwords.

## Running the application

### Environment variables

- `DB_DATA_ROOT=./data` defines the directory where data files will be saved.

- `DB_TREE_T=4` defines the t-value on B-tree indexes.

- `PW_VARIANT=argon2id` defines which password hashing algorithm to use. This may be set to `argon2i`,
  `argon2d`, or `argon2id`.

- `PW_VERSION=13` defines which algorithm version to use. This may be set to `10` or `13`.

- `PW_MEM_COST=1024` defines how many kilobytes to assign to the algorithm. Higher values take more
  time to compute than lower values, but are more secure.

- `PW_TIME_COST=2` defines the number of times the algorithm will be run. Higher values will take
  more time to compute, but are more secure.

- `PW_LANES=2` defines the number of threads to use when computing hashes. Higher values will take
  more time to compute, but are more secure.

- `PW_THREAD_MODE=parallel` indicates whether to use parallel or sequential algorithms when computing
  hashes. This may be set to either `parallel` or `sequential`.

- `PW_HASH_LEN=128` defines the length of the resulting password hashes.

- `PW_SECRET_FILE` optionally defines a file whose contents will be used as part of the encryption
  process. If this is not defined, then it defaults to an empty value.

- `PW_AD_FILE` optionally defines a file whose contents will be used as part of the encryption
  process. If this is not defined, then it defaults to an empty value.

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

## Index Strategy

This DBMS uses a B-Tree for all indexes that are stored on-disk. By default, the tree uses a t-value
of `4` (3-8 keys per level), but may be configured with the `DB_TREE_T` environment variable. Changing
this value between runs does not affect pre-existing indexes. A reasonable custom value for this
(assuming a 64-bit machine with 4096-byte pages) would be between `64` if indexing on 2 integers,
or `85` when indexing with one integer. This allows for better optimizations by the operating system
when loading the indexes into memory.

## REPL Commands

| Command                 | Description                                                 |
|-------------------------|-------------------------------------------------------------|
| `.h[elp]`               | Print the help text.                                        |
| `.q[uit]`               | Exit the REPL.                                              |
| `.r[ole] <role>`        | Attempt to connect to the database using the role `<role>`. |
| `.s[pool] [<filename>]` | Start spooling application I/O into the given filename.     |
| `.s[pool] off`          | Stop spooling application I/O.                              |
| `.u[se] <database>`     | Try to connect to the designated database `<database>`.     |

## Supported Language Features

### Roles

Interactions with the DBMS are moderated through `ROLE` objects. Each role is assigned a
unique username and is protected by a password of zero (or more) characters.

#### Create a role

Creating a role requires the `CREATEROLE` permission.

```sql
-- Create a new role
CREATE ROLE role_name [PASSWORD 'pass_text'];
```

- `role_name` indicates the name of the role to create. If a role with the given name already
  exists, then an error is thrown.

- `pass_text` indicates the plain-text password to use for the created user. If no password is
  provided, then this is the equivalent of a blank password.

#### Read role information

Reading role information about a role requires the `READROLE` permission.

```sql
-- Show the list of roles
SHOW ROLES;

-- Show details about a specific role.
SHOW ROLE role_name;
```

- `role_name` indicates the name of the role to show detailed information about.

#### Update role information

Modifying a role requires the `UPDATEROLE` permission.

```sql
-- Change the role's name
ALTER ROLE role_name RENAME TO new_role_name;

-- Change the role's password
ALTER ROLE role_name PASSWORD 'pass_text';
```

- `role_name` indicates the name of the role to create. If a role with the given name already
  exists, then an error is thrown.

- `pass_text` indicates the plain-text password to use for the created user. If no password is
  provided, then this is the equivalent of a blank password.

#### Delete a role

Deleting a role requires the `DELETEROLE` permission.

```sql
-- Remove a role from the database
DROP ROLE role_name;
```

- `role_name` indicates the name of the role to be deleted. If the role does not exist or
  has superuser permissions, then an error will be thrown.

### Permissions

Permissions can be granted to (or revoked from) individual roles at various levels to
control what activities that role may perform within the database. A newly created role
will have no permissions to do anything unless they are either explicitly granted those
permissions or are granted the `SUPERUSER` state.

Any role may be designated as a superuser, which bypasses all permission-checks when
performing actions within the DBMS.

#### Superuser

```sql
-- Mark a user as a superuser
GRANT SUPERUSER TO role_name;
```

- `role_name` indicates the name of the user to receive the permissions.

#### Configuring permissions

```sql
-- Grant permissions
GRANT (ALL | perm_name [, ...]) ON ALL TO role_name;
GRANT (...) ON DATABASE dbname TO role_name;
GRANT (...) ON TABLE [dbname.]tab_name TO role_name;

-- Revoke permissions
REVOKE (ALL | perm_name [, ...]) ON ALL FROM role_name;
REVOKE (...) ON DATABASE dbname FROM role_name;
REVOKE (...) ON TABLE [dbname.]tab_name FROM role_name;
```

- `ALL` indicates that the full set of permissions or scopes should be included in the operation.

- `perm_name` indicates the name of the permission to include in the operation.

- `perm_scope` indicates the scope that the operation should be applied within.

- `role_name` indicates the name of the role that the operation should be applied against.

#### Role permissions

- `CreateRole` allows users to create new roles (`CREATE ROLE`).

- `ReadRole` allows users to read role metadata (`SHOW ROLE`).

- `UpdateRole` allows users to modify role metadata (`ALTER ROLE`).

- `DeleteRole` allows users to remove existing roles (`DROP ROLE`).

- `GrantRole` allows users to update role-related permissions (`GRANT`).

#### Database permissions

- `CreateDatabase` allows users to create new databases (`CREATE DATABASE`).

- `ReadDatabase` allows users to read database metadata (`SHOW DATABASE`).

- `UpdateDatabase` allows users to modify database metadata (`ALTER DATABASE`).

- `DeleteDatabase` allows users to delete existing databases (`DROP DATABASE`).

- `GrantDatabase` allows users to update database-related permissions (`GRANT`).

#### Table permissions

- `CreateTable` allows users to create new tables (`CREATE TABLE`).

- `ReadTable` allows users to read table metadata (`SHOW TABLE`).

- `UpdateTable` allows users to update table metadata (`ALTER TABLE`).

- `DeleteTable` allows users to delete existing tables (`DROP TABLE`).

- `GrantTable` allows users to update table-related permissions (`GRANT`).

#### Record permissions

- `CreateRecord` allows users to create new records (`INSERT ...`).

- `ReadRecord` allows users to read record data (`SELECT ...`).

- `UpdateRecord` allows users to update existing records (`UPDATE ...`).

- `DeleteRecord` allows users to delete existing records (`DELETE ...`).

- `GrantRecord` allows users to update record-related permissions (`GRANT`).

#### Permission scope

- `ALL` grants global permissions that override any permissions at a lower level.

- `DATABASE` grants permissions within the given database, that overrides
  permissions at lower levels.

- `TABLE` grants permissions within the given table.

#### Showing Permissions

```sql
-- Show the list of roles with global role-based permissions.
SHOW GRANTS ON ROLES;

-- Show the list of roles with global database-based permissions.
SHOW GRANTS ON DATABASES;

-- Show the list of roles with global table-based permissions.
SHOW GRANTS ON TABLES;

-- Show the list of roles with global record-based permissions.
SHOW GRANTS ON RECORDS;

-- Show the list of roles with database-scoped database permissions.
SHOW GRANTS ON DATABASE [dbname];

-- Show the list of roles with database-scoped table permissions.
SHOW GRANTS ON TABLES IN DATABASE [dbname];

-- Show the list of roles with database-scoped record permissions.
SHOW GRANTS ON RECORDS IN DATABASE [dbname];

-- Show the list of roles with table-scoped table permissions.
SHOW GRANTS ON TABLE [<dbname>.]<tablename>;

-- Show the list of roles with table-scoped record permissions.
SHOW GRANTS ON RECORDS IN TABLE [<dbname>.]<tablename>;
```

### Databases

Databases are collections of information that can be grouped together.

A default database (named: `default`) is initialized on the application's first run.

#### Create a database

Creating a new database requires the `CREATEDB` permission.

```sql
-- Create a new database
CREATE DATABASE dbname;
```

- `dbname` indicates the name of the database to create. If a database with the given name
  already exists, then an error message will be returned and no action will be taken.

#### Read database information

Reading database information requires the `READDB` permission.

```sql
-- Show the list of databases
SHOW DATABASES;

-- Show information about one database
SHOW DATABASE dbname;
```

- `dbname` indicates the name of the database to read information about. If no database
  with the given name exists, then an error will be thrown.

#### Update database information

Updating database information requires the `UPDATEDB` permission.

```sql
-- Rename the database
ALTER DATABASE dbname RENAME TO new_dbname;
```

- `dbname` indicates the name of the database to be altered. If no such database exists,
  then an error is thrown.

- `new_dbname` indicates the new name of the database to be assigned. If a database with
  this name already exists, then an error will be thrown.

### Tables

Relations within this DBMS are represented as tables. Each table is separated into columns
(also referred to as "fields" and "attributes"), and may have an optional primary-key to
uniquely identify each record within the relation.

#### Create a table

Creating a table requires the `CREATETABLE` permission.

```sql
CREATE TABLE tab_name (col_name DATA_TYPE [, col_name DATA_TYPE, ...]);

CREATE TABLE tab_name(col_name DATA_TYPE [, ...] [, PRIMARY KEY (col_name [, col_name, ...] ) ] );

CREATE TABLE dbname.tab_name(col_name DATA_TYPE, ...);
```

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

#### Read table information

Reading a table's name and metadata requires the `READTABLE` permission.

```sql
-- Show the list of tables
SHOW TABLES;

-- Show an individual table's metadata
SHOW TABLE tab_name;
SHOW TABLE dbname.tab_name;
```

- `tab_name` indicates the name of the table to show information about.

- `dbname` allows reading information from a database other than the one the user is
  currently connected to.

####  Update table information

Modifying a table's metadata requires the `UPDATETABLE` permission.

```sql
-- Use the database name
ALTER TABLE dbname.tab_name (...);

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

- `tab_name` indicates the name of the table to modify. If the table does not exist, then
  an error will be thrown.

- `new_name` indicates the new name for the renamed table. If a table with that name already
  exists, then an error will be thrown.

- `col_name` indicates the name of the column to rename, add, or drop. The column must exist
  for the `RENAME`, `DROP` and `ALTER` sub-commands to work.

- `new_col_name` indicates the name to assign to the renamed column. If the old column name
  does not exist, or the new column name is a duplicate, then this will throw an error.

#### Delete a table

Removing a table from the database requires the `DELETETABLE` permission.

```sql
-- Remove a table from the current database
DROP TABLE tab_name;

-- Remove a table from another database
DROP TABLE dbname.tab_name;
```

- `tab_name` indicates the name of the table to remove from the database.

- `dbname` is an optional parameter that allows tables to be removed from other databases.

### Records

Records are collections of user-defined data from `TABLE` elements. They may also be referred
to as "tuples" and "rows". If a table has a defined Primary Key, then all records within the
table must have a unique, non-null primary key associated with them. This rule is enforced
during insertions and updates, as well as during `ALTER TABLE` operations that affect the
primary key.

#### Create records

Creating (inserting) records into a table requires the `CREATERECORD` permission.

```sql
-- Insert values into the table.
INSERT INTO tab_name VALUES (val, ...);
INSERT INTO tab_name (col, ...) VALUES (val, ...);
INSERT INTO dbname.tab_name VALUES (val, ...);
```

- `tab_name` indicates the name of the table that records will be inserted into.

- `dbname` is an optional parameter that allows insertions to be done into other databases.

- `col` is an optional parameter that allows columns to be inserted out-of-order. Note that
  each column listed must be unique, must be part of the relation named `tab_name`, and must
  include all columns from the primary-key.

- `val` indicates the position that values may be inserted into the table.

#### Read records

Reading (selecting) records from a table requires the `READRECORD` permission on every
table that is included in the query.

```sql
-- Read records from a table
SELECT (* | col_name [, ...]) FROM tab_name;
SELECT (...) FROM dbname.tab_name;

-- Perform a Cartesian product between two tables
SELECT (...) FROM tab_name CROSS JOIN rhs_table;

-- Perform a more traditional join between two tables
SELECT (...) FROM tab_name (LEFT | RIGHT | INNER | OUTER) JOIN rhs_table ON col_a = col_b;

-- Filter the query's results using some criteria 
SELECT (...) WHERE criteria;

-- Concatenate two SELECT statements together
SELECT (...) UNION SELECT (...);

-- Calculate the difference between two SELECT statements
SELECT (...) DIFFERENCE SELECT (...);

-- Calculate the intersection between two SELECT statements
SELECT (...) INTERSECT SELECT (...);
```

- `tab_name` indicates the name of the table that will be read.

- `dbname` allows tables to be read from other databases.

- `col_name` allows specific columns to be selected for reading. Alternatively, the `*`
  token may be used to read all columns. Where convenient, these may be prefixed with
  the table's name. If no such column exists, then a `NULL` value will be returned.

- `rhs_table` indicates that the name of another table that is being joined as part of
  the query. Note that these may also be prefixed with database names.

- `col_a = col_b` indicates the condition for joining tables.

- `criteria` indicates the conditional criteria for filtering results.

When filtering results, criteria may be applied according to the following rules:

1. Simple arithmetic operators may be used against constant values or against
   attribute values: `>` (more than), `<` (less than), `=` (equal to), `<>` (not equal to),
   `>=` (greater than or equal to), `<=` (less than or equal to).

2. Boolean operators may be used to group comparisons together:
   
   2. `(A OR B)` indicates that one or both of `A` and `B` must be `true`.
   
   3. `(A AND B)` indicates that both `A` and `B` must be `true`.
   
   4. `NOT (A)` indicates that the value of `A` must be `false`.

3. Null operators `IS [NOT] NULL` checks whether a value is null.

#### Update records

Updating records requires the `UPDATERECORD` permission.

```sql
-- Update records within the provided table
UPDATE tab_name SET col_name = col_val [, ...] [WHERE criteria];
UPDATE dbname.tab_name SET (...);
```

- `tab_name` indicates the name of the table where the updated records reside.

- `dbname` allows records to be updated in another database's table.

- `col_name = col_val` indicates the column to set and the value to apply.

- `criteria` allows the update to filter which records should be updated.

#### Delete records

Deleting records requires the `DELETERECORD` permission.

```sql
-- Remove records within the provided table
DELETE FROM tab_name [WHERE criteria];
DELETE FROM dbname.tab_name (...);
```

- `tab_name` indicates the name of the table which records will be removed from.

- `dbname` allows records to be deleted from another database's table.

- `criteria` allows the operation to filter which records should be deleted.
