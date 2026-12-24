//! index.json and the manifests as read from the site.

use gamedata::cdn::{index_path, manifest_path, ContractError, Index, Manifest};
use gamedata::SCHEMA;
use serde::de::DeserializeOwned;

use crate::accept::accept;
use crate::limits::{INDEX_BYTES, MANIFEST_BYTES};
use crate::{Error, Fetch, Result};

fn read<T: DeserializeOwned>(fetch: &dyn Fetch, path: &str, limit: u64) -> Result<T> {
    let bytes = fetch.fetch(path, limit)?;
    serde_json::from_slice(&bytes).map_err(|source| Error::Json { what: path.to_string(), source })
}

/// Which release the site has now.
pub fn read_index(fetch: &dyn Fetch) -> Result<Index> {
    let index: Index = read(fetch, &index_path(), INDEX_BYTES)?;
    if index.format != SCHEMA {
        return Err(ContractError::Format(index.format).into());
    }
    Ok(index)
}

/// Checked: nothing in it can lead outside a database folder.
pub(crate) fn read_manifest(fetch: &dyn Fetch, release: u32) -> Result<Manifest> {
    let manifest: Manifest = read(fetch, &manifest_path(release), MANIFEST_BYTES)?;
    if manifest.release != release {
        return Err(Error::Refused(format!("manifest {release} is of release {}", manifest.release)));
    }
    accept(&manifest)?;
    Ok(manifest)
}
