// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

use std::sync::Arc;
use std::sync::OnceLock;

use reqsign_core::FileRead;
use reqsign_core::FileReadDyn;

static DEFAULT_FILE_READ: OnceLock<Arc<dyn FileReadDyn>> = OnceLock::new();

/// The file reader signing services give reqsign, to read credential files
/// such as `~/.aws/credentials` or a Google service account key.
///
/// Like [`HttpTransporter`][crate::HttpTransporter], it is chosen once for
/// the process. Applications that run no async runtime install a reader
/// built on blocking `std::fs`; everyone else keeps the default.
pub struct ReqsignFileReader;

impl ReqsignFileReader {
    /// Install the process-wide file reader.
    ///
    /// The first installed reader wins. Later calls are ignored. Install it
    /// before building any operator, since services set up their credential
    /// loaders when they are built.
    pub fn install_default(reader: impl FileRead) {
        let _ = DEFAULT_FILE_READ.set(Arc::new(reader));
    }

    /// The reader services should use: the installed one; else, with the
    /// `reqsign-file-read-tokio` feature, reqsign's tokio reader; else one
    /// that reports every read as an error (credentials then come only from
    /// the environment and the service's configuration).
    pub fn default_reader() -> Arc<dyn FileReadDyn> {
        DEFAULT_FILE_READ.get_or_init(fallback).clone()
    }
}

#[cfg(feature = "reqsign-file-read-tokio")]
fn fallback() -> Arc<dyn FileReadDyn> {
    Arc::new(reqsign_file_read_tokio::TokioFileRead)
}

#[cfg(not(feature = "reqsign-file-read-tokio"))]
fn fallback() -> Arc<dyn FileReadDyn> {
    Arc::new(reqsign_core::NoopFileRead)
}
