/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Uwe Martin
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

//! Integration tests for MariaDB user credential management (`SqlInterfaceUsers`).

use aquarium_control::database::sql_interface::SqlInterface;
use aquarium_control::database::sql_interface_users::{
    SqlInterfaceUsers, UserManagementError, UserStore,
};
use aquarium_control::database::sql_test_query_strings::SQL_TABLE_USERS;
use aquarium_control::utilities::config::{read_config_file_with_test_database, ConfigData};

#[test]
// Verifies SqlInterfaceUsers end-to-end CRUD lifecycle against MariaDB (list, create, duplicate rejection, bcrypt verification, password update, delete, and not-found errors) using test database #70.
// [itest->SW_REQ__tools__user_management_db]
fn test_sql_interface_users_crud_lifecycle() {
    let config: ConfigData = read_config_file_with_test_database(
        "config/aquarium_control_test_generic.toml".to_string(),
        70,
    );
    let mut sql_interface = SqlInterface::new(config.sql_interface.clone())
        .expect("Initialization of SQL interface for test #70 failed.");
    SqlInterface::truncate_table(&mut sql_interface, SQL_TABLE_USERS.to_string())
        .expect("Failed to truncate users table.");

    let mut users = SqlInterfaceUsers::connect(&config.sql_interface)
        .expect("Direct SqlInterfaceUsers::connect failed.");

    // Initially empty
    assert!(users.list_users().unwrap().is_empty());
    assert!(!users.user_exists("alice").unwrap());

    // Create two users and verify sorted listing
    users.create_user("charlie", "charlie-pass").unwrap();
    users.create_user("alice", "alice-pass-1").unwrap();
    assert_eq!(
        users.list_users().unwrap(),
        vec!["alice".to_string(), "charlie".to_string()]
    );
    assert!(users.user_exists("alice").unwrap());

    // Reject duplicate username
    assert_eq!(
        users.create_user("alice", "another-pass"),
        Err(UserManagementError::UserAlreadyExists("alice".to_string()))
    );

    // Verify stored bcrypt password
    assert!(users.verify_user("alice", "alice-pass-1").unwrap());
    assert!(!users.verify_user("alice", "wrong-pass").unwrap());

    // Update password and verify old password fails while new password succeeds
    users.update_password("alice", "alice-pass-2").unwrap();
    assert!(!users.verify_user("alice", "alice-pass-1").unwrap());
    assert!(users.verify_user("alice", "alice-pass-2").unwrap());

    // Delete user and confirm removal
    users.delete_user("alice").unwrap();
    assert!(!users.user_exists("alice").unwrap());
    assert_eq!(users.list_users().unwrap(), vec!["charlie".to_string()]);

    // Updating, verifying, or deleting a missing user returns UserNotFound
    assert_eq!(
        users.update_password("alice", "new-pass"),
        Err(UserManagementError::UserNotFound("alice".to_string()))
    );
    assert_eq!(
        users.verify_user("alice", "alice-pass-2"),
        Err(UserManagementError::UserNotFound("alice".to_string()))
    );
    assert_eq!(
        users.delete_user("alice"),
        Err(UserManagementError::UserNotFound("alice".to_string()))
    );
}
