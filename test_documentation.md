## 1. Test Environment Setup

To ensure isolated and repeatable tests, a dedicated `tests/` directory is established parallel to the project root, populated with files spanning different age brackets relative to the current execution date.

### Directory Layout
```text
base/
├── batch_file_mover/          # Rust source code & binary
└── tests/                     # Isolated test dataset
    ├── billing_current.txt    # Active file (should NOT be moved)
    ├── billing_jan_2025.txt   # Historical file (older than 3 months)
    └── billing_oct_2025.txt   # Historical file (older than 3 months)



MacOS/Linux: ./target/release/batch_file_mover --source ../tests
Windows:
Powershell: .\target\release\batch_file_mover.exe --source "..\tests"
CMD: .\target\release\batch_file_mover.exe --source ..\tests

After movement (example thresold movement no of months given for testing is 3):

```text
../tests/
├── billing_current.txt        # <--- Retained (Newer than 3-month threshold)
└── Moved_data/
    ├── 202501/
    │   └── billing_jan_2025.txt
    ├── 202501.zip             # <--- Compressed archive of January 2025 records
    ├── 202510/
    │   └── billing_oct_2025.txt
    └── 202510.zip             # <--- Compressed archive of October 2025 records






