use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Item, ItemId};

/// One entry in an item operation's batch response.
#[derive(Debug, Serialize, Deserialize)]
pub struct BatchEntry<T, E> {
    /// The successful result, if the server supplied one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<T>,
    /// The individual failure, if the server supplied one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<E>,
}

/// A failure retrieving a single item in a batch. Free-form messages are discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ItemsGetAllError {
    /// Item could not be found.
    ItemNotFound,
    /// The SDK reported an internal error.
    Internal,
    /// The server returned an unrecognized failure category.
    #[serde(other)]
    Unknown,
}

/// A failure writing a single item in a batch. Free-form messages are discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ItemUpdateFailureReason {
    /// Item data failed validation.
    ItemValidationError,
    /// The operation was forbidden.
    ItemStatusPermissionError,
    /// The item version was incorrect.
    ItemStatusIncorrectItemVersion,
    /// A referenced file was not found.
    ItemStatusFileNotFound,
    /// The item was too large.
    ItemStatusTooBig,
    /// The item was not found.
    ItemNotFound,
    /// The SDK reported an internal error.
    Internal,
    /// The server returned an unrecognized failure category.
    #[serde(other)]
    Unknown,
}

/// Results returned by a batch item read.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemsGetAllResponse {
    /// Individual results in server order.
    pub individual_responses: Vec<BatchEntry<Item, ItemsGetAllError>>,
}

/// Results returned by a batch item creation.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemsUpdateAllResponse {
    /// Individual results in server order.
    pub individual_responses: Vec<BatchEntry<Item, ItemUpdateFailureReason>>,
}

/// An empty success object in the Go SDK's deletion response.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteSuccess {}

/// Results returned by a batch deletion.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemsDeleteAllResponse {
    /// Individual results indexed by item ID.
    pub individual_responses: BTreeMap<ItemId, BatchEntry<DeleteSuccess, ItemUpdateFailureReason>>,
}
