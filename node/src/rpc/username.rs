use std::{str::FromStr, sync::Arc};

use jsonrpsee::core::RpcResult;
use jsonrpsee::proc_macros::rpc;

use jsonrpsee::types::ErrorObjectOwned;
use sc_client_api::Backend;
use sp_api::ProvideRuntimeApi;
use sp_blockchain::HeaderBackend;
use sp_core::H160;
use sp_runtime::traits::Block as BlockT;

use solochain_template_runtime::apis::UsernameRuntimeApi;

#[rpc(server)]
pub trait UsernameApi<B> {
    /// Fetch username by Ethereum address (hex string like 0xabc...).
    #[method(name = "get_username")]
    fn get_username(&self, eth: String) -> RpcResult<Option<String>>;
}

pub struct UsernameRpc<C, B> {
    client: Arc<C>,
    _marker: std::marker::PhantomData<B>,
}

impl<C, B> UsernameRpc<C, B> {
    pub fn new(client: Arc<C>) -> Self {
        Self {
            client,
            _marker: Default::default(),
        }
    }
}

const ERR_INVALID_PARAMS: i32 = -32602;
const ERR_RUNTIME_DISPATCH: i32 = -32000;
const ERR_RUNTIME_BUSINESS: i32 = -32001;

impl<C, Block> UsernameApiServer<<Block as BlockT>::Hash> for UsernameRpc<C, Block>
where
    Block: BlockT,
    C: ProvideRuntimeApi<Block> + HeaderBackend<Block> + Send + Sync + 'static,
    C::Api: UsernameRuntimeApi<Block>,
{
    fn get_username(&self, eth: String) -> RpcResult<Option<String>> {
        let addr = H160::from_str(&eth).or_else(|_| {
            let s = eth.trim_start_matches("0x");
            hex::decode(s)
                .ok()
                .and_then(|v| (v.len() == 20).then(|| H160::from_slice(&v)))
                .ok_or_else(|| {
                    ErrorObjectOwned::owned(
                        ERR_INVALID_PARAMS,
                        "invalid eth address",
                        Option::<String>::None,
                    )
                })
        })?;

        let at = self.client.info().best_hash;
        let api = self.client.runtime_api();

        let res = api.get_username(at, addr).map_err(|e| {
            ErrorObjectOwned::owned(ERR_RUNTIME_DISPATCH, "runtime error", Some(e.to_string()))
        })?;

        res.map_err(|e| {
            ErrorObjectOwned::owned(
                ERR_RUNTIME_BUSINESS,
                "fail to fetch username",
                Some(e.to_string()),
            )
        })
    }
}
