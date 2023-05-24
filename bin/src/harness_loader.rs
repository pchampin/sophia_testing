use std::{path::PathBuf, sync::Arc};

use sophia::{
    api::MownStr,
    iri::Iri,
    resource::{Loader, LoaderError, LocalLoader, loader::LocalLoaderError},
};

pub struct HarnessLoader {
    local: LocalLoader,
}

impl HarnessLoader {
    /// Constructor
    pub fn new(caches: Vec<(IriBuf, PathBuf)>) -> Result<Self, HarnessLoaderError> {
        let mut local = LocalLoader::new(caches)?;
        local.add(Iri::new_unchecked("file://".into()), PathBuf::from("/"))?;
        Ok(Self { local })
    }

    pub fn arced(self) -> Arc<Self> {
        Arc::new(self)
    }

    pub fn caches(&self) -> &[(IriBuf, PathBuf)] {
        self.local.caches()
    }

    // TODO not used until I include an appropriate throttling mechanism.
    #[expect(dead_code)]
    fn get_remote(&self, iri: IriBuf) -> Result<(Vec<u8>, String), LoaderError> {
        let url = reqwest::Url::parse(iri.as_str())
            .map_err(|err| LoaderError::UnsupportedIri(iri.clone(), err.to_string()))?;
        let resp = reqwest::blocking::get(url)
            .map_err(|err| LoaderError::Other(iri.clone(), Box::new(err)))?
            .error_for_status()
            .map_err(|err| {
                if err.status().unwrap_or_default().as_u16() == 404 {
                    LoaderError::NotFound(iri.clone())
                } else {
                    LoaderError::Other(iri.clone(), Box::new(err))
                }
            })?;
        let ctype = resp
            .headers()
            .get("content-type")
            .and_then(|h| h.to_str().ok())
            .map(|c| c.split(';').next().unwrap())
            .unwrap_or("application/octet-stream")
            .to_string();
        let body = resp
            .bytes()
            .map_err(|err| LoaderError::Other(iri.clone(), Box::new(err)))?
            .into_iter()
            .collect();
        Ok((body, ctype))
    }
}

impl Loader for HarnessLoader {
    fn get<T: std::borrow::Borrow<str>>(
        &self,
        iri: Iri<T>,
    ) -> Result<(Vec<u8>, String), LoaderError> {
        log::trace!("HarnessLoader::get(self, {iri:?})");
        #[expect(clippy::bind_instead_of_map)] // only because some code is commented out
        self.local.get(iri.as_ref()).or_else(|err| {
            // if matches!(err, LoaderError::UnsupportedIri(..)) {
            //     let iri = iri.map_unchecked(|t| t.borrow().to_string().into());
            //     self.get_remote(iri)
            // } else {
            //     Err(err)
            // }
            Err(err)
            // TODO enable remote loading above once we have a throttling mechanism in place
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum HarnessLoaderError {
    #[error("{0}")]
    Local(
        #[from]
        #[source]
        LocalLoaderError,
    ),
}

type IriBuf = Iri<MownStr<'static>>;
