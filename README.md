# 3D Modeling app

Usefull commands

```sh
cargo build  # build
cargo run    # run
cargo test   # test
cargo fmt    # format
cargo clippy # lint
```

# Architecture
Subfolders designations :

- Domain:
  - Entity: unique object (ex: user)
  - ValueObject: non unique object, data holder (ex: adress with city, country, etc)
  - Service: execute an operation and verify business logic
  - Tests / Unit
    - Entities

- Application:
  - Dto: tranfer object from domain to infrastructure
  - Interface: port, allow infra <-> application comunication
    - In / Out
  - UseCase: process made of multiple actions (ex: withdrawing money)

- Infrastructure:
  - In:
    - Controller: input requests to the application
    - Presenter: mapper / formatter for domain data, injected by controller in use case
  - Out (or Gateways):
    - Adapter: implementation for outgoing requests from the application, get the data and format for the contrat
    - Storage : type of storage with necessary repositiory and methods inside 

# Tests
Tests may be found in each sub-root folder (Domain / Application / Infrastructure)
and are exectued using 
```sh
cargo test # at sub-root folder
cargo test --workspace # at root folder
```

## Naming
Here is the naming convention for the tests:

usually
1. the name of the tested function
2. optionnal: special function calling context
3. kind of test
   
as: `[name_of_function]_[with_context]_[kind_of_test]`

the different kind of test are :
| name             | expectation                                        |
| ---------------- | -------------------------------------------------- |
| `test`           | expect normal execution                            |
| `diversity_test` | expect normal execution with different data sample |
| `failure_test`   | expect error                                       |

exemple: 
```rust
fn divide_number_with_division_by_zero_failure_test()
```
This `divide function` should not panic but return a `Result<>` with the correct error provided