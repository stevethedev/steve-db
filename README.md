# README #

## Requirements

Progress: 
```
[============================o----------]
```

1. ☑ Queries are a subset of the ANSI SQL Standard.
2. ☑ The database can be initialized.
    1. ☑ Provide the relation's name.
    2. ☑ Provide authorized users.
3. ☐ The database uses data definitions (SDL).
    1. ☑ Relation names.
    2. ☐ Creation date.
    3. ☐ Updated date.
    4. ☐ Number of fields in the relation.
    5. ☑ Primary keys.
    6. ☑ Create tables.
    7. ☑ Delete tables.
    8. ☑ Modify tables.
4. ☐ Fields
    1. ☑ Field names.
    2. ☑ Field data types (Integer + Char)
    3. ☑ Field length in bytes.
    4. ☐ Field starting position.
    5. ☐ Whether the field is part of the file. 
    6. ☐ Alter field type.
5. ☐ The database supports manipulation (DDL).
    1. ☑ Insert tuples.
    2. ☑ Delete tuples.
    3. ☑ Update tuples.
    4. ☑ Read tuples.
    5. ☑ Enforce keys.
    6. ☑ Retrieve tuples
    7. ☐ Refer to columns with table-name ("table.column").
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
6. ☐ The database stores content to disk.
    1. ☐ Database metadata.
    2. ☐ Table metadata.
    3. ☐ Tuple data.
    4. ☐ Index data.

## Default settings

The default user is `dbuser` and the default password is `dbpass`. These can be changed using
`ALTER ROLE dbuser RENAME TO <newuser>;` and `ALTER ROLE dbuser PASSWORD <newpass>;` respectively.
