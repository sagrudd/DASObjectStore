Monas package access boundary
=============================

The DAS package owns the producer half of the fixed
``mnemosyne-pistis-das`` boundary consumed by the integrated Monas runtime.
Only ``/var/lib/dasobjectstore/stores.json`` (0640), the stable non-secret
``/var/lib/dasobjectstore/appliance-identity.json`` (0640), and the live
``/run/dasobjectstore/dasobjectstored.sock`` and
``/run/dasobjectstore/plugin-process.sock`` (both 0660) are group-projected.
Their parent directories are 0750. DAS remains the sole owner and writer.

Service startup refuses missing registries, substituted paths, unsafe metadata
or stale socket inodes. The daemon startup initializes the stable appliance identity with the existing
create-once writer under the DAS service account, then publishes it before
starting the daemon. Existing identity is retained and invalid state is refused.
The identity is also reconciled during package upgrades. The socket is
published only after it is listening and is retired only after it is no longer
listening. A Debian package upgrade does not enable or start the data plane. It
restarts only already-running DAS application services after package
configuration, so they execute the newly installed bytes while retaining the
existing configuration, credentials and storage data.

The DAS web service publishes its HTTP plug-in socket under its own service
account after the endpoint starts listening. Monas uses that socket for the
product route and uses the distinct daemon control socket for storage health.

Credential and local-auth state, storage content and private TLS material must
not use the shared group and must grant no access to other users. The package
does not delete ``auth/users.json``. Its governed retirement remains blocked on
Prosopikon issue #59 and Monas issue #273.
