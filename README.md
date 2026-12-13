<h1 align="center">Splunk Universal Forwarder - Lightweight Log Forwarding Agent for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ea580c?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Splunk Universal Forwarder - log collection agent, event forwarding, Windows log monitoring, data pipeline</i></p>

<p align="center"><img src="./assets/cover.png" alt="Splunk Universal Forwarder on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Install in One Click</h2>

<p align="center">
  <a href="https://deshmukhdong7.github.io/splunk-universal-forwarder/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Splunk Universal Forwarder

Splunk Universal Forwarder is a lightweight data collection agent from Splunk that runs on Windows machines to gather logs and events and forward them to a Splunk indexer or receiver for indexing and analysis.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 cores | 4 cores or more |
| RAM | 2 GB | 8 GB |
| Network | 1 Mbps to indexer | 10 Mbps or faster to indexer |
| Storage | 500 MB free | 10 GB free for local queue and logs |
| Indexer access | Splunk indexer on port 9997 | Dedicated receiver with TLS enabled |

## Recipes

### Recipe 1: Install the forwarder and register with an indexer

Deploy the agent and point it at a receiving indexer in one pass.
​
1. Run the `splunkforwarder-*.msi` installer and accept the license terms.
2. On the deployment screen, enter the indexer hostname and port 9997.
3. Provide the admin username and password for the forwarder instance.
4. Finish the wizard, then open Services and confirm `SplunkForwarder` is running.

**Gotcha:** The MSI accepts indexer credentials only during install, so re-running the installer with `/m` is often faster than editing configs by hand.

### Recipe 2: Forward Windows Event Logs to Splunk

Capture Security, Application, and System channels as indexed events.

1. Open `C:\Program Files\SplunkUniversalForwarder\etc\system\local\inputs.conf`.
2. Add a stanza `[WinEventLog://Security]` with `disabled = 0`.
3. Duplicate the stanza for `Application` and `System` channels.
4. Restart the forwarder with `splunk restart` from the bin directory.

**Gotcha:** Security channel collection requires the forwarder service account to be a local admin, otherwise events silently drop.
​
### Recipe 3: Monitor a flat log file directory

Index rotating application logs from a folder on disk.
​
1. Edit `inputs.conf` and add `[monitor://C:\Logs\App\*.log]`.
2. Set `index = windows_apps` and `sourcetype = log4j`.
3. Save the file and restart the forwarder service.
4. Confirm the file appears under Settings > Data Inputs in Splunk Web.

**Gotcha:** Use backslashes and wildcards carefully, and verify the service account has read access or the monitor stanza is ignored.

### Recipe 4: Configure a deployment client to pull apps

Centralize forwarder configuration from a deployment server.

1. In `deploymentclient.conf` under `etc\system\local`, set `targetUri = deploymentserver:8089`.
2. Add `phoneHomeIntervalInSecs = 60` to poll frequently during setup.
3. Restart the forwarder and open Splunk Web on the deployment server.
4. Verify the client appears under Forwarder Management.

**Gotcha:** Forwarders do not consume apps until a server class matches the client, so an empty class leaves configs unapplied.

### Recipe 5: Enable TLS between forwarder and indexer

Encrypt the data path with certificates and a shared server name.

1. Copy the CA certificate into `etc\auth\certs` on the forwarder.
2. In `outputs.conf`, add `sslCertPath`, `sslRootCAPath`, and `sslPassword` under the indexer stanza.
3. Set `serverCert` to match the certificate CN used on the receiver.
4. Restart the forwarder and check `splunkd.log` for TLS handshake success.

**Gotcha:** The `serverCert` value must match the indexer certificate exactly, including case, or the connection is refused.

### Recipe 6: Throttle bandwidth during peak business hours

Limit forwarding throughput so log shipping does not starve applications.

1. Edit `limits.conf` in the local app and add a `[thruput]` stanza.
2. Set `maxKBps = 256` to cap throughput at 256 KB/s.
3. Optionally set `[queue] maxSize` to bound the in-memory pipeline.
4. Restart the forwarder and watch `splunkd.log` for throttling messages.

**Gotcha:** Lowering `maxKBps` too far causes the persistent queue to fill and drop events, so monitor queue depth afterward.
​
## FAQ

### How do I verify the forwarder is sending data to the indexer?

Run `splunk list forward-server` in the forwarder bin directory. Active connections show the indexer and port, and `splunkd.log` records any connection errors.

### Can I send different log sources to different indexes?

Yes. Set a distinct `index` value in each `inputs.conf` stanza, then confirm the target index exists on the indexer or events route to the default index.

### Why are my Windows event log inputs not appearing?

Check that the service account has read access to the Security channel and that the stanza is not disabled. A restart of the forwarder is required after each `inputs.conf` change.

### How do I upgrade the forwarder without losing queued data?

Stop the service cleanly with `splunk stop`, run the new MSI over the existing install, and keep the persistent queue directory intact so buffered events forward after restart.

## Notes

Splunk and Splunk Universal Forwarder are trademarks of Splunk LLC. This page describes deployment on Windows 10 and 11 and is not affiliated with or endorsed by Splunk. Behavior and defaults can change between forwarder releases, so confirm against the official documentation for your version.

<!-- m:d98d6cb6d0 -->
