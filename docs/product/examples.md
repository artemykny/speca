# Product examples

## Migrate a feature directory to a custom entity

```text
Before                      After
features (Directory)        features (Features)
└── login (Directory)       └── login (Feature)
    └── spec.md (File)
```

Speca cannot change an existing entity’s type. A temporary name lets you create the new collection alongside the original and migrate the login specification before reusing its path.

1. Define a `Feature` entity type and a `Features` entity type that accepts `Feature` children.
2. Create an entity named `features_tmp` of type `Features` alongside `features/`.
3. Create a child named `login` of type `Feature` under `features_tmp`.
4. Use the information in `features/login/spec.md` to populate the new `login` entity’s fields.
5. Delete the original `features` entity, then rename `features_tmp` to `features`.
6. Commit the type definitions and the migration together in one Git commit.

## Change the fields of the Feature type

```text
Before
login (Feature)
└── limitations: SSO only
```

Changing the `Feature` definition affects every existing feature. The steps below show how `login` changes.

1. Add `owner` and `notes` as content fields. Each feature is invalid until a user or agent fills in both.

   ```text
   login (Feature, invalid)
   ├── limitations: SSO only
   ├── owner (required): unset
   └── notes (optional): unset
   ```

2. Fill in the new fields on each feature.

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   ├── owner (required): Identity team
   └── notes (optional): Uses the company identity provider.
   ```

3. Rename `owner` to `maintainer`.

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   ├── maintainer (required): Identity team
   └── notes (optional): Uses the company identity provider.
   ```

4. Remove `notes` and confirm its deletion from existing features. References to `notes` follow the [field deletion rules](entities/dependencies.md#deleting-an-entity-or-content-field).

   ```text
   login (Feature, valid)
   ├── limitations: SSO only
   └── maintainer (required): Identity team
   ```
