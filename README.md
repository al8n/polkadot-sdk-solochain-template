# Introduction

This is around a 2-hours work for the assignment. The optional feature is not implemented as time limitation.

# Steps to reproduce requirments

1. Run Node A

  ```
  cargo run --release --bin solochain-template-node -- \
    --chain local \
    --alice --validator \
    --base-path /tmp/alice \
    --node-key 0000000000000000000000000000000000000000000000000000000000000001 \
    --port 30333 --rpc-port 9933 --prometheus-port 9615 --rpc-cors all
  ```

2. In another terminal (Run Node B)

  ```
  cargo run --release --bin solochain-template-node -- \
    --chain local \
    --bob --validator \
    --base-path /tmp/bob \
    --node-key 0000000000000000000000000000000000000000000000000000000000000002 \
    --port 30334 --rpc-port 9934 --prometheus-port 9616 \
    --rpc-cors all \
    --bootnodes /ip4/127.0.0.1/tcp/30333/p2p/<NODE_A_LOCAL_PEER_ID>
  ```

  Do not forget to replace NODE_A_LOCAL_PEER_ID to the output of `local_peer_id` from the Node A log

3. Install the metadata information through subxt

   ```
   subxt metadata -f bytes > username.scale --url http://127.0.0.1:9933
   ```

4. Generate a ethereum address for testing

   ```
   cargo run --bin unamedb generate --username alice
   ```

   Some output will be like
   ```
   eth: 0x197a29119acb95baa64eb2ad03d86b3c08290afd
   username: alice
   ```

5. Set the username for ethereum address
   ```
   cargo run --bin unamedb set --username alice --eth 0x197a29119acb95baa64eb2ad03d86b3c08290afd
   ```

   The output will be

   ```
   UsernameSet => account=0x197a29119acb95baa64eb2ad03d86b3c08290afd, username=alice
   ```

6. Fetch the username from Node B

   ```
   curl -s -H 'Content-Type: application/json' \
       -d '{"jsonrpc":"2.0","id":1,"method":"get_username","params":["0x197a29119acb95baa64eb2ad03d86b3c08290afd"]}' \
       http://127.0.0.1:9934
   ```
