# README #

## Requirements

Progress: 
```
[==================================o-]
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
4. ☐ Fields
    1. ☑ Field names.
    2. ☑ Field data types (Integer + Char)
    3. ☑ Field length in bytes.
    4. ☒ Field starting position.
    5. ☒ Whether the field is part of the file. 
    6. ☐ Alter field type.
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

### Database Storage Strategy

This DBMS stores databases in separate directories, which are then indexed in `db.index` using
the database's name as a key. This is an optimization that allows for quick lookups and renaming;
names are centrally stored in the base data-root directory, so directory traversal is not necessary.

### Table Storage Strategy

This DMBS stores tables in separate directories, which are then indexed by `table.index` using the
table's name as a key.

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
