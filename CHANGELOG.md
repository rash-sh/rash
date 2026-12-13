# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v3.1.2](https://github.com/rash-sh/rash/tree/v3.1.2) - 2026-12-13

### Fixed

- docs: Render replace examples without mangling regex syntax ([f97da75](https://github.com/rash-sh/rash/commit/f97da7522faa482a4c00fd7403708b8b267a0da8))

### Build

- deps: Update Rust crate console to v0.16.7 ([dba9c3b](https://github.com/rash-sh/rash/commit/dba9c3b6e9dbe14c6d1d1649af4ff46798126bc8))
- deps: Update Rust crate rcgen to v0.14.11 ([85d89ba](https://github.com/rash-sh/rash/commit/85d89ba76033f49d5864b82dc7bb13c3bab91c7d))
- deps: Update Rust crate ipc-channel to v0.23.2 ([6d187a2](https://github.com/rash-sh/rash/commit/6d187a23d0839473525881c8ee09e14d247852ef))
- deps: Update Rust crate redis to v1.8.4 ([fb4bba9](https://github.com/rash-sh/rash/commit/fb4bba97c66bc86ef9652ad8112d1a339084c3c1))
- deps: Update Rust crate serde_json to v1.0.156 ([77bc76d](https://github.com/rash-sh/rash/commit/77bc76dd620f4133cf11d19a90c1ad4d9dc77e1b))
- deps: Update Rust crate serde_json to v1.0.157 ([586680f](https://github.com/rash-sh/rash/commit/586680fb534922edbdc65de10ec0148ca4a88139))
- deps: Update Rust crate rcgen to v0.14.12 ([38075ae](https://github.com/rash-sh/rash/commit/38075aefe6fa7bd49e1f311959a546ec553b3d6f))
- deps: Update Rust crate console to v0.16.8 ([6080b2a](https://github.com/rash-sh/rash/commit/6080b2ae5343966e0e48819bbea8629f648c9484))
- deps: Update Rust crate aws-config to v1.14.0 ([e77c725](https://github.com/rash-sh/rash/commit/e77c725af74a3b3eb315b4549d492350c1f3dbc8))
- deps: Update Rust crate env_logger to v0.11.13 ([4d75a83](https://github.com/rash-sh/rash/commit/4d75a83ccf366c40da5f4d66af9a438fc5b84f98))
- deps: Update Rust crate serde to v1.0.230 ([7b1194a](https://github.com/rash-sh/rash/commit/7b1194a07e59faa772ce17154772e258898baa7d))
- deps: Update Rust crate aws-sdk-s3 to v1.164.0 ([ba9fd3a](https://github.com/rash-sh/rash/commit/ba9fd3a5bb159f573924a3ec44b25b1bcfb137c8))
- deps: Update Rust crate rand to v0.10.5 ([8a32645](https://github.com/rash-sh/rash/commit/8a32645b7d9e84000480645405d936e83f9bd65b))
- deps: Update Rust crate aws-sdk-s3 to v1.165.0 ([04470ac](https://github.com/rash-sh/rash/commit/04470acdcfd3475d87c43664da1636c6bafdaccc))
- deps: Update Rust crate chrono to v0.4.46 ([9f1e7fa](https://github.com/rash-sh/rash/commit/9f1e7fab11908f0947e53b63cf20e4d6d49634f5))
- deps: Update clechasseur/rs-clippy-check action to v6.1.3 ([6c0fea8](https://github.com/rash-sh/rash/commit/6c0fea808f7fc8d5cae1073344f2b444dfc221b4))
- deps: Update Rust crate similar to v3.3.0 ([10b037d](https://github.com/rash-sh/rash/commit/10b037d135d9333d96c8bda63a8be2f1a10e00b8))
- deps: Update Rust crate redis to v1.8.5 ([3528133](https://github.com/rash-sh/rash/commit/352813364bb7139c1f5ec50a875df7f53db12dd8))
- deps: Update Rust crate walkdir to v3 ([a92b62d](https://github.com/rash-sh/rash/commit/a92b62d27767cd33a9e5e9faa0faee78ac01ec4e))

## [v3.1.1](https://github.com/rash-sh/rash/tree/v3.1.1) - 2026-12-03

### Fixed

- docker: Remove hardcoded platform to enable multi-arch builds ([17f5db9](https://github.com/rash-sh/rash/commit/17f5db9f4360fb2d86d5d3647bba41fbbb86d087))

## [v3.1.0](https://github.com/rash-sh/rash/tree/v3.1.0) - 2026-12-02

### Added

- networkd: Support arbitrary systemd configuration sections ([2bfd373](https://github.com/rash-sh/rash/commit/2bfd3735ed3b31339dd90a108f0f3a0a618788c5))

### Fixed

- ci: Use --locked instead of --frozen for cross-compilation ([079cc59](https://github.com/rash-sh/rash/commit/079cc592593971c825dbf046a7c9c2e5142dec75))
- grub: Support native GRUB 2 commands on Arch and other distributions ([f77b835](https://github.com/rash-sh/rash/commit/f77b8357d23d15d5306da51e391bd32f8a90352a))

### Documentation

- Derive LLM discovery from generated documentation ([6635045](https://github.com/rash-sh/rash/commit/6635045ea3b6be18c07abc67efb4d26808c9ee97))

### Build

- deps: Update Rust crate zip to v9 ([6d067e4](https://github.com/rash-sh/rash/commit/6d067e488434f98a55dd3750d398bc248bde164b))
- deps: Update Rust crate uuid to v1.28.0 ([bca7ab9](https://github.com/rash-sh/rash/commit/bca7ab9583664fd3487215bc84e10adfcc1a94bb))
- deps: Update Rust crate syn to v3.0.7 ([7d0ecca](https://github.com/rash-sh/rash/commit/7d0ecca8b2d0739fdb0d7841d10b1c7f4c090fdb))
- deps: Update Rust crate zip to v9.0.1 ([aaae390](https://github.com/rash-sh/rash/commit/aaae390ce1c1ade4d77a803c34d3833fe8b5d094))
- deps: Update Rust crate serde_json to v1.0.152 ([1ee8684](https://github.com/rash-sh/rash/commit/1ee86844829f88a2a849979599f9a54735f3f023))
- deps: Update Rust crate serde_json to v1.0.154 ([fcfeb8b](https://github.com/rash-sh/rash/commit/fcfeb8bea7a65407f50feb102e83f79e290be588))
- deps: Update Rust crate syn to v3.0.8 ([e696fba](https://github.com/rash-sh/rash/commit/e696fba48f8723c0762f9f3ca13956cfe16a8176))
- deps: Update Rust crate zip to v9.0.2 ([fb4c07a](https://github.com/rash-sh/rash/commit/fb4c07a9833c47ac79b1f79763fd096b1ab0b19a))
- deps: Update Rust crate schemars to v1.2.3 ([ca04919](https://github.com/rash-sh/rash/commit/ca04919f69ddc6ab7274e6394377c5b690f96f1b))
- deps: Update Rust crate sha2 to v0.11.1 ([330bf9e](https://github.com/rash-sh/rash/commit/330bf9ea7db04766920ef44d57530189142f7ea1))
- deps: Update Rust crate syn to v3.0.9 ([70d2647](https://github.com/rash-sh/rash/commit/70d26475bb44d21ba71b03c3998fa491c00c49ee))
- deps: Update Rust crate zip to v9.0.3 ([0da2597](https://github.com/rash-sh/rash/commit/0da2597821eeba1142c438d36c53c75dc1b927c9))
- deps: Update rust Docker tag to v1.99.1 ([e9a46c5](https://github.com/rash-sh/rash/commit/e9a46c597a860e274285ead3736d4cfd332530e1))
- deps: Update Rust crate zip to v9.0.4 ([c248581](https://github.com/rash-sh/rash/commit/c248581eb58797ea715559d4bec58c0884509bdb))
- deps: Update clechasseur/rs-clippy-check action to v6.1.1 ([22cc2ac](https://github.com/rash-sh/rash/commit/22cc2ac13129d26680ab8d87c847da5367be4470))
- deps: Update Rust crate libc to v0.2.191 ([a8aa4c9](https://github.com/rash-sh/rash/commit/a8aa4c969dd1985541c7305977daea5ff069d510))
- deps: Update Rust crate zip to v9.0.5 ([129b47c](https://github.com/rash-sh/rash/commit/129b47c759f54634801b4b6ea856f22dbabf6a0a))
- deps: Update aws-sdk-rust monorepo to v1.13.0 ([8a559fb](https://github.com/rash-sh/rash/commit/8a559fb98f223d8e21d80f4c25358fe737300424))
- deps: Update Rust crate aws-sdk-s3 to v1.154.0 ([df61809](https://github.com/rash-sh/rash/commit/df618097d6bbed70c543564930799ecdcdce5667))
- deps: Update Rust crate aws-sdk-s3 to v1.155.0 ([fa47f80](https://github.com/rash-sh/rash/commit/fa47f8067ae519340df38e65ee28dcd1397854bf))
- deps: Update Rust crate redis to v1.8.0 ([b186861](https://github.com/rash-sh/rash/commit/b1868618b0626b7f53712f769100c05eaa47ab35))
- deps: Update Rust crate uuid to v1.29.0 ([59a29b7](https://github.com/rash-sh/rash/commit/59a29b7133f95fdc0cf1e90063f4ef67f40ed753))
- deps: Update Rust crate ipc-channel to v0.23.1 ([0b866c9](https://github.com/rash-sh/rash/commit/0b866c90ef8d938d009e4cdbe09afbe905cae870))
- deps: Update Rust crate similar to v3.2.1 ([c726547](https://github.com/rash-sh/rash/commit/c72654741a069b1286cf26aa0af4aafa379c7cfc))
- deps: Update Rust crate zip to v9.1.0 ([fe4d992](https://github.com/rash-sh/rash/commit/fe4d9925dfa419d96a3965945dbe3b782d77616c))
- deps: Update Rust crate zip to v9.1.1 ([9744f01](https://github.com/rash-sh/rash/commit/9744f011798e9df5f8104040f5b1c3645bd1f952))
- deps: Update Rust crate zip to v9.1.2 ([8e6bbaf](https://github.com/rash-sh/rash/commit/8e6bbaf4fe0d6bcb050dd8b88c04b9e4a84ff7be))
- deps: Update Rust crate ignore to v0.4.34 ([33b88cf](https://github.com/rash-sh/rash/commit/33b88cf78c7211ed27d5df6cc5b22532b124c0b2))
- deps: Update Rust crate zip to v9.1.3 ([9bb5d46](https://github.com/rash-sh/rash/commit/9bb5d46f54894917675a2254443a0cfd71fe8bbd))
- deps: Update Rust crate aws-sdk-s3 to v1.156.0 ([9d85229](https://github.com/rash-sh/rash/commit/9d8522991b44884f9885c05f17dc1d9a39995854))
- deps: Update Rust crate xattr to v1.7.0 ([a429603](https://github.com/rash-sh/rash/commit/a429603c0b29d2e40aed8e1e713d585eb1de156f))
- deps: Update Rust crate redis to v1.8.1 ([ca27b9b](https://github.com/rash-sh/rash/commit/ca27b9b8557fc2a94e2381637c4a37436dfcd9b1))
- deps: Update Rust crate aws-sdk-s3 to v1.157.0 ([5a8dce5](https://github.com/rash-sh/rash/commit/5a8dce56fd6184dc6b05e6de031e7651c989df5b))
- deps: Update Rust crate log to v0.4.35 ([07b24ae](https://github.com/rash-sh/rash/commit/07b24aef190533831b9499b0ffeb9b5117383435))
- deps: Update Rust crate zip to v9.2.0 ([308260c](https://github.com/rash-sh/rash/commit/308260caf26d3f437e7701ad94d9d41f7426e958))
- deps: Update Rust crate zip to v9.3.0 ([75c7e29](https://github.com/rash-sh/rash/commit/75c7e29e0bec014e7b2d91b0685902a53665ac9e))
- deps: Update dependency ubuntu to v26 ([5485003](https://github.com/rash-sh/rash/commit/548500364470397d9d3c00e254c4bc1c1bdf268f))
- deps: Update Rust crate zip to v9.4.0 ([2f797d8](https://github.com/rash-sh/rash/commit/2f797d848ac1e90fecce5deef31125461b81069d))
- deps: Update Rust crate zip to v9.4.1 ([1ec10ed](https://github.com/rash-sh/rash/commit/1ec10ed3a665895d0a34cd9d04f9f8e14cd83d36))
- deps: Update Rust crate flate2 to v1.1.11 ([4a7b6de](https://github.com/rash-sh/rash/commit/4a7b6deb45af28662c565d9be37436ac4eff0af5))
- deps: Update Rust crate uuid to v1.29.1 ([bcad1f3](https://github.com/rash-sh/rash/commit/bcad1f377d6af9e66db62fddcfda97453744b415))
- deps: Update Rust crate zip to v9.4.2 ([4bdeb68](https://github.com/rash-sh/rash/commit/4bdeb680b771800f75565f584aaf5917327cb48d))
- deps: Update Rust crate uuid to v1.29.2 ([944a25e](https://github.com/rash-sh/rash/commit/944a25e133ea42dfc9d199e9224348300f5a042e))
- deps: Update Rust crate zip to v9.5.0 ([8873537](https://github.com/rash-sh/rash/commit/887353729903977a8a4969ed465aa5a190ac09b5))
- deps: Update Rust crate syn to v3.0.10 ([315e72f](https://github.com/rash-sh/rash/commit/315e72f50a351ef2ff21fe3b9833100b6c04c3c5))
- deps: Update aws-sdk-rust monorepo to v1.13.1 ([da27b99](https://github.com/rash-sh/rash/commit/da27b997f68a126ab09e206a474b0df0ef104171))
- deps: Update Rust crate rpassword to v7.5.5 ([448e75e](https://github.com/rash-sh/rash/commit/448e75e7d40df005d9db8edc30df5388e40bec3c))
- deps: Update aws-sdk-rust monorepo to v1.13.2 ([5a85dce](https://github.com/rash-sh/rash/commit/5a85dce98ec3c6e51e10fea9c627c2aaeef8fd30))
- deps: Update Rust crate zip to v9.5.1 ([5d193f8](https://github.com/rash-sh/rash/commit/5d193f814bc0760bab5c81ff83f00ee71ca05bcd))
- deps: Update Rust crate redis to v1.8.2 ([a9adb53](https://github.com/rash-sh/rash/commit/a9adb53375e86daab0e2309dd93289914faa1e05))
- deps: Update rust Docker tag to v1.100.0 ([d4a79a3](https://github.com/rash-sh/rash/commit/d4a79a38c60d358d869aeff0d172637c980e1cb7))
- deps: Update Rust crate zip to v9.6.0 ([2eafd20](https://github.com/rash-sh/rash/commit/2eafd201641e305ebfbc2086ad0e37f87abc3327))
- deps: Update Rust crate nix to 0.32 ([32c1db8](https://github.com/rash-sh/rash/commit/32c1db852b8c958684749a9932f134f5f3496bf4))
- deps: Update Rust crate rand to v0.10.4 ([77dea26](https://github.com/rash-sh/rash/commit/77dea269ca4ec2fb4a5ae90c70c66083af9b2f7d))
- deps: Update clechasseur/rs-clippy-check action to v6.1.2 ([71d3b2f](https://github.com/rash-sh/rash/commit/71d3b2fedb3e475eea70d37861e6fbd4cba57682))
- deps: Update Rust crate uuid to v1.29.3 ([e818cba](https://github.com/rash-sh/rash/commit/e818cbabe12635f7481c61eeee55296ade2d0f91))
- deps: Update Rust crate zip to v9.6.1 ([dc7ac1c](https://github.com/rash-sh/rash/commit/dc7ac1c0e73b656f3c05ced5a8c735f9a2ec6cfc))
- deps: Update Rust crate zip to v9.7.0 ([885d474](https://github.com/rash-sh/rash/commit/885d474dffc4fb1836984572b954c3c3a2e982c0))
- deps: Update aws-sdk-rust monorepo to v1.13.3 ([ad1cdf2](https://github.com/rash-sh/rash/commit/ad1cdf2e05264a9a68dfae4e645fd06de65845e1))
- deps: Update Rust crate regex to v1.13.2 ([82e21af](https://github.com/rash-sh/rash/commit/82e21afb9aa1485af281de04560c8a22f421ae9f))
- deps: Update Rust crate redis to v1.8.2 ([d8ca9ae](https://github.com/rash-sh/rash/commit/d8ca9ae9bc1906d271bfc90aefc1b0f3d64b2839))
- deps: Migrate rash to MiniJinja 3 ([c0249be](https://github.com/rash-sh/rash/commit/c0249beb16b560854ffb9005bd6db3a16c68f6b9))
- deps: Update Rust crate minijinja to v3.1.0 ([0b014cb](https://github.com/rash-sh/rash/commit/0b014cb6a7f77c88f64c1ff1bae507e72ee9a9c7))
- deps: Update Rust crate aws-sdk-s3 to v1.161.0 ([ab97ebd](https://github.com/rash-sh/rash/commit/ab97ebd30dc5a9aaf3eabcb5a2ca05916a16d092))
- deps: Update Rust crate zip to v9.7.2 ([52970e8](https://github.com/rash-sh/rash/commit/52970e8f6576290d3aa502dd0b5749f50975e940))
- deps: Update Rust crate zip to v9.7.3 ([1534f9e](https://github.com/rash-sh/rash/commit/1534f9e5078570bb8c500d92d0aa50d56cd00366))
- deps: Update Rust crate zip to v9.8.0 ([e45035a](https://github.com/rash-sh/rash/commit/e45035aeef685829838a76e0661300aa01e07531))
- deps: Update Rust crate serde_with to v3.25.0 ([cfe23db](https://github.com/rash-sh/rash/commit/cfe23db6b022346f597a1a6957792c5cd0ba3a93))
- deps: Update Rust crate zip to v9.8.1 ([31089d2](https://github.com/rash-sh/rash/commit/31089d2371b9fa0fbd93ab060ebe5b55ca09f8a4))
- deps: Update Rust crate env_logger to v0.11.12 ([19c6050](https://github.com/rash-sh/rash/commit/19c60504b1064eb30679d8d0630e931bd72f454c))
- deps: Update Rust crate walkdir to v2.5.1 ([3dbb10a](https://github.com/rash-sh/rash/commit/3dbb10a19b8ee4fbe4a10bc3078ac4e30367fa6d))
- deps: Update dependency ubuntu to v26 ([b481be7](https://github.com/rash-sh/rash/commit/b481be7c1cc6bec5f30d8474d27ee36e16df9cbe))
- deps: Update Rust crate ignore to v0.4.35 ([0cd56ca](https://github.com/rash-sh/rash/commit/0cd56ca0c575ffa8ace53e2b7aa0faf464e375ec))
- deps: Update Rust crate redis to v1.8.3 ([fd05657](https://github.com/rash-sh/rash/commit/fd05657e7d65ae9585f37dd1588cfd527b2a494b))
- deps: Update Rust crate zip to v9.8.2 ([857b387](https://github.com/rash-sh/rash/commit/857b3870c3bf1309415e685cc8b33485452e2eba))
- deps: Update aws-sdk-rust monorepo to v1.13.4 ([56a16d2](https://github.com/rash-sh/rash/commit/56a16d28c0f6168af3147e1f55d06772ef455970))
- deps: Update Rust crate sha2 to v0.11.2 ([8a72eaf](https://github.com/rash-sh/rash/commit/8a72eaffd34de8fa993bd49b78a208cc590acba2))
- deps: Update Rust crate zip to v9.9.0 ([b3f0bd5](https://github.com/rash-sh/rash/commit/b3f0bd5312093161771d5a66d7fba2db8655cc89))
- deps: Update Rust crate aws-sdk-s3 to v1.163.0 ([042b3e7](https://github.com/rash-sh/rash/commit/042b3e7729fd63065f6cb13a196edc62284ebdf5))
- deps: Update Rust crate sha2 to v0.11.3 ([10a8e90](https://github.com/rash-sh/rash/commit/10a8e909c6d423d841361eaa385c11ef0a5a8832))
- deps: Update rust Docker tag to v1.100.1 ([fef41d1](https://github.com/rash-sh/rash/commit/fef41d181395f731206735942bde3ab59e080fa1))

## [v3.0.0](https://github.com/rash-sh/rash/tree/v3.0.0) - 2026-10-08

### Added

- core: Rework task runtime around structured results and managed processes ([3226fb0](https://github.com/rash-sh/rash/commit/3226fb003648eb27df0d4a174c97ded90f3d9851))
  - **BREAKING**: rework task runtime around structured results and managed processes

### Documentation

- Clarify Rash as local automation ([0a4f65a](https://github.com/rash-sh/rash/commit/0a4f65a067d66c65581485181fccb2279e20702b))

### Build

- deps: Update mindsers/changelog-reader-action action to v2.4.0 ([e3aae8d](https://github.com/rash-sh/rash/commit/e3aae8d42527135fde7e33e7cdc62d1b0065150b))
- deps: Update aws-sdk-rust monorepo to v1.8.17 ([1729648](https://github.com/rash-sh/rash/commit/172964821627cde230f2358683053dbff1c7a195))
- deps: Update Rust crate serde_json to v1.0.150 ([597d675](https://github.com/rash-sh/rash/commit/597d675c899629973e5e2ed54391377c6984f10c))
- deps: Update Rust crate rpassword to v7.5.3 ([a9d83bb](https://github.com/rash-sh/rash/commit/a9d83bb69968d27424ab810469ca99be9fb1aa8e))
- deps: Update Rust crate similar to v3.1.1 ([950bef6](https://github.com/rash-sh/rash/commit/950bef6bcaf71d1353e9bc344e6708c46ed87171))
- deps: Update Rust crate log to v0.4.30 ([444b0fd](https://github.com/rash-sh/rash/commit/444b0fd7ae898bdc0da87730e9a47e65eab5b8b9))
- deps: Update Rust crate reqwest to v0.13.4 ([8ee6d72](https://github.com/rash-sh/rash/commit/8ee6d722e0d866b9442e72cfb14ba6e9afd26a71))
- deps: Update Rust crate aws-sdk-s3 to v1.134.0 ([7d97d99](https://github.com/rash-sh/rash/commit/7d97d9999396b0939650cba36563b889d3e3051c))
- deps: Update rust Docker tag to v1.96.0 ([5d88d74](https://github.com/rash-sh/rash/commit/5d88d748bbc0f63ed4115fae569a34b5b0df2653))
- deps: Update Rust crate redis to v1.2.2 ([1383b11](https://github.com/rash-sh/rash/commit/1383b111ac3e3592f7b414a0490f2437a9d7ccb1))
- deps: Update Rust crate uuid to v1.23.2 ([a61e46f](https://github.com/rash-sh/rash/commit/a61e46fa8db9bf8eaf34202aadedd5ec2dc0f3e0))
- deps: Update Rust crate rpassword to v7.5.4 ([b1bd018](https://github.com/rash-sh/rash/commit/b1bd018882f4cad9ba4ab53e272742e53d5db74f))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v43.205.2 ([722646e](https://github.com/rash-sh/rash/commit/722646eb427c2430310bcdb7620354dc30b3db9b))
- deps: Update Rust crate log to v0.4.31 ([94d014f](https://github.com/rash-sh/rash/commit/94d014fe7b0b41bf149f0b39b8050db19347829a))
- deps: Update aws-sdk-rust monorepo to v1.8.18 ([032c8d1](https://github.com/rash-sh/rash/commit/032c8d17b06e3faa4527b999547032aad2333ca3))
- deps: Update Rust crate log to v0.4.32 ([fa5247a](https://github.com/rash-sh/rash/commit/fa5247a559bc9b8b9eba33c5b5a2fde8391a0290))
- deps: Update Rust crate chrono to v0.4.45 ([109eae4](https://github.com/rash-sh/rash/commit/109eae4c451c02c66b8d759f41f3c95fac234231))
- deps: Update Rust crate serde_with to v3.21.0 ([460ff9f](https://github.com/rash-sh/rash/commit/460ff9f1b359c342d6e6dccbc06c4cb5207b8a2e))
- deps: Update Rust crate ignore to v0.4.26 ([202ebc0](https://github.com/rash-sh/rash/commit/202ebc06e9ebcd4ac896280322c2f519d48a89ca))
- deps: Update Rust crate uuid to v1.23.3 ([ec9ce30](https://github.com/rash-sh/rash/commit/ec9ce3006e1a8340e0ebe8dbf5cc623fa3bb6261))
- deps: Update Rust crate regex to v1.12.4 ([0663e28](https://github.com/rash-sh/rash/commit/0663e28147808708ff05b4476a11d89d75459dc7))
- deps: Update Rust crate time to v0.3.48 ([59567c9](https://github.com/rash-sh/rash/commit/59567c96789c7006dc05d484151d251e8658c5bd))
- deps: Update Rust crate aws-sdk-s3 to v1.136.0 ([d4b4c93](https://github.com/rash-sh/rash/commit/d4b4c93112f87fe4c6e36385aab6fd6dfa8ff49b))
- deps: Update Rust crate redis to v1.2.3 ([6d6f842](https://github.com/rash-sh/rash/commit/6d6f8420c96e9a662a2bc2bbefff84b6c324cff6))
- deps: Update Rust crate byte-unit to v5.2.3 ([4350f54](https://github.com/rash-sh/rash/commit/4350f54df33c442f41404617888e212acf0e461e))
- deps: Update Rust crate aws-sdk-s3 to v1.137.0 ([84f1a81](https://github.com/rash-sh/rash/commit/84f1a811076303e3b472b29fbffa27f94ce24d12))
- deps: Update Rust crate syn to v2.0.118 ([2a3f106](https://github.com/rash-sh/rash/commit/2a3f1062edfb52712cdcadfdac9243da696b6972))
- deps: Update Rust crate minijinja to v2.21.0 ([2071ebe](https://github.com/rash-sh/rash/commit/2071ebe515a92afa2bdc39abeb8f619395201061))
- deps: Update Rust crate redis to v1.2.4 ([11b9b10](https://github.com/rash-sh/rash/commit/11b9b10a2b82399418bdce64b51fb0a39c58b8c4))
- deps: Update Rust crate log to v0.4.33 ([d1acd29](https://github.com/rash-sh/rash/commit/d1acd29c793d1f7ba87842b686e5c6b549224e83))
- deps: Update Rust crate quote to v1.0.46 ([d14269e](https://github.com/rash-sh/rash/commit/d14269e745e47d9720e32ffe3da108509c9e418c))
- deps: Update Rust crate time to v0.3.48 - abandoned ([f221dd3](https://github.com/rash-sh/rash/commit/f221dd369fdf45ad94cdd0e63a0103064f191156))
- deps: Update Rust crate itertools to 0.15 ([ae018f8](https://github.com/rash-sh/rash/commit/ae018f8283910ef36ec66504805f7b72b7d9abbb))
- deps: Update actions/checkout action to v7 ([ff7f7c1](https://github.com/rash-sh/rash/commit/ff7f7c1b922e0cd5fa4bd757100c8f887c6eb391))
- deps: Update Rust crate time to >=0.3, <0.3.52 ([4d01e5b](https://github.com/rash-sh/rash/commit/4d01e5b1e182a91402e53a4d780a8343bb72a4e4))
- deps: Update actions/cache action to v6 ([9961fdc](https://github.com/rash-sh/rash/commit/9961fdcafd773e69a451089b83fb813e885f58dd))
- deps: Update clechasseur/rs-clippy-check action to v6.0.5 ([5689b31](https://github.com/rash-sh/rash/commit/5689b31ac4497052b369e67fc3f6f77e384d284d))
- deps: Update Rust crate uuid to v1.23.4 ([97c6f2a](https://github.com/rash-sh/rash/commit/97c6f2a323007e5c277bfca38998b0669c030212))
- deps: Update pre-commit hook alessandrojcm/commitlint-pre-commit-hook to v9.26.0 ([fd662e4](https://github.com/rash-sh/rash/commit/fd662e43e435d19179b9fa053fd2f4f6a807243b))
- deps: Update Rust crate env_logger to v0.11.11 ([523c020](https://github.com/rash-sh/rash/commit/523c0208cc3606fb25358a0c31d190dcad3be4f4))
- deps: Update Rust crate byte-unit to v5.2.4 ([4556c32](https://github.com/rash-sh/rash/commit/4556c325fd4a1ed46a77395c6f1701f2ed1979b6))
- deps: Update Rust crate redis to v1.3.0 ([4768880](https://github.com/rash-sh/rash/commit/4768880abc89925f21b14999a3220e7d7f97f728))
- deps: Update Rust crate byte-unit to v5.2.5 ([84971b0](https://github.com/rash-sh/rash/commit/84971b07c3ab5b7cfe2d2edc75eef2b1059f3aca))
- deps: Update Rust crate quick-xml to 0.41 ([2b7c892](https://github.com/rash-sh/rash/commit/2b7c892d82085252e11a443a0673be3036801bb5))
- deps: Update Rust crate time to >=0.3, <0.3.53 ([70a61bd](https://github.com/rash-sh/rash/commit/70a61bdb991e536ac12866bb97fb1b4bb9bb1eb2))
- deps: Update Rust crate console to v0.16.4 ([c3d150f](https://github.com/rash-sh/rash/commit/c3d150f172c622bc28f350679f2906a478864370))
- deps: Update Rust crate ignore to v0.4.27 ([7b50b8d](https://github.com/rash-sh/rash/commit/7b50b8d0d2e15326d51795ca22f9e818f56f1df7))
- deps: Update Rust crate time to >=0.3, <0.3.54 ([c32e8cc](https://github.com/rash-sh/rash/commit/c32e8ccae50317c6e331bd64d2ab20c6c34bb8e6))
- deps: Update rust Docker tag to v1.96.1 ([39879b7](https://github.com/rash-sh/rash/commit/39879b7f936b2ec252cdb0f888f20f0a50c948eb))
- deps: Update Rust crate rand to v0.10.2 ([cd196f6](https://github.com/rash-sh/rash/commit/cd196f6952e5cf393f4e4386e72a7168c3a6e390))
- deps: Update Rust crate mdbook-preprocessor to v0.5.4 ([2034855](https://github.com/rash-sh/rash/commit/2034855d5aeb5120e3e24f87eb757fa57699fe7e))
- deps: Update Rust crate mdbook-core to v0.5.4 ([6ff2297](https://github.com/rash-sh/rash/commit/6ff2297c8c7d408b28fbfa9640492dca30cbf612))
- deps: Update Rust crate mdbook-driver to v0.5.4 ([3f70192](https://github.com/rash-sh/rash/commit/3f70192738f6ef1966c0fd8ad768e4524eed9424))
- deps: Bump cmov from 0.5.3 to 0.5.4 ([9597d8b](https://github.com/rash-sh/rash/commit/9597d8b3dc1d7f78446e2d8e9feaa9f3d3a6fcf3))
- deps: Update Rust crate aws-config to v1.9.0 ([6d7506e](https://github.com/rash-sh/rash/commit/6d7506ebbdb96fa6f5ad56c23bf4832501346e48))
- deps: Update Rust crate aws-sdk-s3 to v1.138.0 ([feed358](https://github.com/rash-sh/rash/commit/feed358b503d385019ca3d2e4afcd597d052b45f))
- deps: Update Rust crate regex to v1.13.0 ([ee3869b](https://github.com/rash-sh/rash/commit/ee3869b18df7edff22f8fe752ebf00b760a4f914))
- deps: Update rust Docker tag to v1.97.0 ([bd603a5](https://github.com/rash-sh/rash/commit/bd603a53e0c80d1f37c334fd77df4a0440186225))
- deps: Update Rust crate ignore to v0.4.28 ([aa32e3c](https://github.com/rash-sh/rash/commit/aa32e3c5dc5f2ff920abb5298546f2690aaffd05))
- deps: Update Rust crate uuid to v1.23.5 ([a0ac9bf](https://github.com/rash-sh/rash/commit/a0ac9bf6ee140efa25811c32e89bd9d1a9a268fd))
- deps: Update Rust crate aws-config to v1.9.0 ([989fa05](https://github.com/rash-sh/rash/commit/989fa05b2ac8275d1e98dabe9ea9e1fcc86e892f))
- deps: Update Rust crate aws-sdk-s3 to v1.112.0 [SECURITY] ([899412c](https://github.com/rash-sh/rash/commit/899412ccd4b1c8d859ed1430e5639bdf803b5679))
- deps: Update Rust crate aws-sdk-s3 to v1.138.0 ([6dabfca](https://github.com/rash-sh/rash/commit/6dabfca5ed96c98260d881f179ea0a100e282d71))
- deps: Update KSXGitHub/github-actions-deploy-aur action to v4.2.0 ([3d1b24e](https://github.com/rash-sh/rash/commit/3d1b24e35d807bcc4d32cf8390196490379ab0e3))
- deps: Update Rust crate redis to v1.4.0 ([c4bfc4f](https://github.com/rash-sh/rash/commit/c4bfc4f41558ccd4f51eb07e50111f638a82355f))
- deps: Update Rust crate syn to v2.0.119 ([b64a2a4](https://github.com/rash-sh/rash/commit/b64a2a44611de65660e8fd3a05d13b26a3738543))
- deps: Update Rust crate ignore to v0.4.29 ([9a116ed](https://github.com/rash-sh/rash/commit/9a116ed4844e7553c263f8a3fc0e1712a345c70c))
- deps: Update Rust crate regex to v1.13.1 ([939410d](https://github.com/rash-sh/rash/commit/939410d594cf8cba07d27a1e25cff71af640c59e))
- deps: Update Rust crate uuid to v1.24.0 ([ded7b0a](https://github.com/rash-sh/rash/commit/ded7b0ae3c5b911f0deea0ba85a41ec1295aa85a))
- deps: Update Rust crate aws-sdk-s3 to v1.138.1 ([679bbd0](https://github.com/rash-sh/rash/commit/679bbd0ffb51b950051f972a0c942efec13e278a))
- deps: Update rust Docker tag to v1.97.1 ([4049c60](https://github.com/rash-sh/rash/commit/4049c60af4408f50fbbe8eb89875cb97f7a7d1af))
- deps: Update Rust crate redis to v1.4.1 ([7c8fbac](https://github.com/rash-sh/rash/commit/7c8fbacc82171f2dad17a7502851d08c3bbb9013))
- deps: Update Rust crate ignore to v0.4.30 ([219c7fd](https://github.com/rash-sh/rash/commit/219c7fd75772cf7127ade0ae53c52a588ce502d2))
- deps: Update Rust crate proc-macro2 to v1.0.107 ([6fd0f27](https://github.com/rash-sh/rash/commit/6fd0f2704538bb3d206678eaee2f495cfcb685bb))
- deps: Update Rust crate quote to v1.0.47 ([cfc6283](https://github.com/rash-sh/rash/commit/cfc6283d2201ccf39d841cb158f5775ba395dfaf))
- deps: Update Rust crate serde to v1.0.229 ([830a5ea](https://github.com/rash-sh/rash/commit/830a5eab3732dd317f19b52dc04a33f97bb10a38))
- deps: Update Rust crate syn to v3 ([d961f4f](https://github.com/rash-sh/rash/commit/d961f4f1ecbee80deae7084dad8ad2f7cb12a9dc))
- deps: Update actions/setup-python action to v7 ([ff45148](https://github.com/rash-sh/rash/commit/ff451487b99582cf3ec9d3b63f3ec82b56fa0118))
- deps: Update Rust crate ignore to v0.4.31 ([36906ce](https://github.com/rash-sh/rash/commit/36906ce421a2cf9ee07179d8cb4b3af7ff58f3f7))
- deps: Update Rust crate serde_json to v1.0.151 ([0b29401](https://github.com/rash-sh/rash/commit/0b294016303604476ceaa0a74dcfcecb428d9d6c))
- deps: Update Rust crate libc to v0.2.187 ([ecd974a](https://github.com/rash-sh/rash/commit/ecd974a900c9a46789862644a0f509470cb2aee9))
- deps: Update Rust crate syn to v3.0.2 ([282c655](https://github.com/rash-sh/rash/commit/282c655abef3ad7c3b9eca859e23c341339211a1))
- deps: Update Rust crate time to >=0.3, <0.3.55 ([9b5bed8](https://github.com/rash-sh/rash/commit/9b5bed809da1a00827f20411a0285dba23ba4583))
- deps: Update Rust crate libc to v0.2.188 ([28983e3](https://github.com/rash-sh/rash/commit/28983e32538ca3048bd2de4c476e10d7e5f0ad1e))
- deps: Update Rust crate glob to v0.3.4 ([e76165d](https://github.com/rash-sh/rash/commit/e76165dbd627b163a9690b4eb5090248dd2b5ccd))
- deps: Update aws-sdk-rust monorepo to v1.10.0 ([cfeee6a](https://github.com/rash-sh/rash/commit/cfeee6a02d95764deed4a8a9fa143a28ebf019a2))
- deps: Update Rust crate libc to v0.2.189 ([e27d31a](https://github.com/rash-sh/rash/commit/e27d31a2e5d16b45db43a07f63e2343a2165590f))
- deps: Update Rust crate syn to v3.0.3 ([f3ebc8c](https://github.com/rash-sh/rash/commit/f3ebc8c86a38ba4582ccab23655d264b0dee38c3))
- deps: Update aws-sdk-rust monorepo to v1.10.1 ([deae9ca](https://github.com/rash-sh/rash/commit/deae9ca19c29bd31d5a7eef3430e84049678ecd5))
- deps: Update clechasseur/rs-clippy-check action to v6.0.6 ([ba590ac](https://github.com/rash-sh/rash/commit/ba590ac95acdfd60f2184b5134712f82710f0efd))
- deps: Update Rust crate schemars to v1.2.2 ([81a5198](https://github.com/rash-sh/rash/commit/81a51987461b97739fab0711f129425cda991599))
- deps: Update Rust crate redis to v1.5.0 ([dffd4c5](https://github.com/rash-sh/rash/commit/dffd4c593916e6830f3dcd66b040ae6cdf7ab9fb))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v43.288.0 ([b61f5c9](https://github.com/rash-sh/rash/commit/b61f5c923fd17f6df559e2f7d5b8ebe9d6aa8946))
- deps: Update Rust crate time to >=0.3, <0.3.56 ([b5c2ff7](https://github.com/rash-sh/rash/commit/b5c2ff77d478cd10415869287b7a506afbf7d8f2))
- deps: Update Rust crate ignore to v0.4.32 ([17ed6a2](https://github.com/rash-sh/rash/commit/17ed6a25cefaf789be10d1a47e55514dc3a5b5e7))
- deps: Update Rust crate ignore to v0.4.33 ([ef1b7bf](https://github.com/rash-sh/rash/commit/ef1b7bfdd3f9cfb06dde61f2fefb9048d9b78a0a))
- deps: Update Rust crate similar to v3.1.2 ([1bc5397](https://github.com/rash-sh/rash/commit/1bc5397c46ef6ade87bba52cbd3142880f6a8c91))
- deps: Update Rust crate serde_with to v3.22.0 ([fbd3c62](https://github.com/rash-sh/rash/commit/fbd3c628da539b6112c1b1abb1c10e4e7a330268))
- deps: Update Rust crate aws-sdk-s3 to v1.141.0 ([87172c5](https://github.com/rash-sh/rash/commit/87172c5a9547a4dee07f7b2bf997188dece07f1a))
- deps: Update Rust crate rcgen to v0.14.9 ([e151106](https://github.com/rash-sh/rash/commit/e15110608942945ac0853a3cbca217d8c625a5d7))
- deps: Update Rust crate base64 to 0.23 ([67efdf4](https://github.com/rash-sh/rash/commit/67efdf45002bc778c4fa9e09dd8a4a7855103f4f))
- deps: Update Rust crate minijinja to v2.22.0 ([d25233c](https://github.com/rash-sh/rash/commit/d25233ce092e8e39d73d32a0da7577e347bdcd3d))
- deps: Update clechasseur/rs-clippy-check action to v6.0.7 ([8df99f5](https://github.com/rash-sh/rash/commit/8df99f5c1da23529b6a34a69f3350da9c5b39ccf))
- deps: Update Rust crate uuid to v1.24.1 ([8050eb6](https://github.com/rash-sh/rash/commit/8050eb61d0b9fde82896c9fd17fa7ef777e2a8a7))
- deps: Update Rust crate redis to v1.6.0 ([135b657](https://github.com/rash-sh/rash/commit/135b6574c1fb4f9168837370b42e832f5912d0bb))
- deps: Update Rust crate similar to v3.2.0 ([9607c80](https://github.com/rash-sh/rash/commit/9607c805eedcef4c4ba6d5aec99b6b7a8261f359))
- deps: Update Rust crate aws-sdk-s3 to v1.142.0 ([7818876](https://github.com/rash-sh/rash/commit/7818876605aa98ae026a456ee30f12830f1e9edf))
- deps: Update rust Docker tag to v1.98.0 ([dbe83b5](https://github.com/rash-sh/rash/commit/dbe83b5f8ced6cbc5bd64f3c32e36403b8ce470a))
- deps: Update aws-sdk-rust monorepo to v1.11.0 ([16182ac](https://github.com/rash-sh/rash/commit/16182ac43bdb5c95a1556694229fa8e297b7ca74))
- deps: Update Rust crate log to v0.4.34 ([fb77982](https://github.com/rash-sh/rash/commit/fb7798204947409bf089a34a1cc0214013a51e53))
- deps: Update Rust crate uuid to v1.25.0 ([233fb92](https://github.com/rash-sh/rash/commit/233fb9273b4205922de80bcc9a38cf5ff8a92c1f))
- deps: Update Rust crate syn to v3.0.4 ([dda2c83](https://github.com/rash-sh/rash/commit/dda2c83fb2927b5b2f26a69cb82eaa3f7d802de7))
- deps: Update Rust crate quick-xml to 0.42 ([b9c5eb4](https://github.com/rash-sh/rash/commit/b9c5eb48e0e8b650d34576f70fcb99ff361533c9))
- deps: Update Rust crate aws-sdk-s3 to v1.144.0 ([74e78ed](https://github.com/rash-sh/rash/commit/74e78edd2d507846f71445316061a8f1d01a5845))
- deps: Update Rust crate uuid to v1.26.0 ([28b45c3](https://github.com/rash-sh/rash/commit/28b45c38d0e05224ab44821540b5bce60408f1e8))
- deps: Update Rust crate flate2 to v1.1.10 ([1670d21](https://github.com/rash-sh/rash/commit/1670d21bf626198e3aaec70e6ab1075e5a8d9eae))
- deps: Update Rust crate rcgen to v0.14.10 ([9839171](https://github.com/rash-sh/rash/commit/98391714708780cbe820413ab69095ce67909248))
- deps: Update Rust crate ipc-channel to 0.23.0 ([2d19097](https://github.com/rash-sh/rash/commit/2d1909716ae86e9e3769458da7b7c00757aaca26))
- deps: Update aws-sdk-rust monorepo to v1.12.0 ([94b0157](https://github.com/rash-sh/rash/commit/94b0157e35a76010541a5b094637634957088dbf))
- deps: Update Rust crate syn to v3.0.5 ([431c83d](https://github.com/rash-sh/rash/commit/431c83dce23acfb928c72ff210b2361a16f73353))
- deps: Update Rust crate redis to v1.7.0 ([e3153fc](https://github.com/rash-sh/rash/commit/e3153fcae95214e243a310c56d7356ebea726988))
- deps: Update Rust crate serde_with to v3.23.0 ([44d86bb](https://github.com/rash-sh/rash/commit/44d86bb9e93118b2f6c5f7fdddf88079c028c8ad))
- deps: Update Rust crate reqwest to v0.13.5 ([f0f9b7a](https://github.com/rash-sh/rash/commit/f0f9b7aac8433525e9246ff10ed117e5f3df590d))
- deps: Update Rust crate prs-lib to v0.5.8 ([83c3076](https://github.com/rash-sh/rash/commit/83c3076709cf34fc5f2ac8913bc01fc11ef514ce))
- deps: Update Rust crate aws-sdk-s3 to v1.146.0 ([9e859b2](https://github.com/rash-sh/rash/commit/9e859b2ad3c1cc71296e639d6f1ffc29790cc2a6))
- deps: Update rust Docker tag to v1.98.1 ([9ac79cf](https://github.com/rash-sh/rash/commit/9ac79cf623c6f6edb9dd88ac77913f5a0058f82b))
- deps: Update Rust crate uuid to v1.26.1 ([bc0fd3b](https://github.com/rash-sh/rash/commit/bc0fd3bedfad1af46c99b63974579c93e6e87e3e))
- deps: Update Rust crate console to v0.16.6 ([b2cb91f](https://github.com/rash-sh/rash/commit/b2cb91fb8e3ac53077e455b4083b54c849e16422))
- deps: Update Rust crate aws-sdk-s3 to v1.146.1 ([dbcc7e2](https://github.com/rash-sh/rash/commit/dbcc7e221365469edfabab2dea8b0750aeecb5ea))
- deps: Update Rust crate byte-unit to v5.2.6 ([0601c27](https://github.com/rash-sh/rash/commit/0601c27e68da1716c92658ea45e15d5486cdbc3a))
- deps: Update Rust crate aws-sdk-s3 to v1.147.0 ([f94e662](https://github.com/rash-sh/rash/commit/f94e66202348c90ebb06076ccb51bde38a6dba62))
- deps: Update Rust crate prs-lib to v0.5.9 ([43d68d2](https://github.com/rash-sh/rash/commit/43d68d2c60b31bef3efb5e72117335afd3c8270b))
- deps: Update Rust crate syn to v3.0.6 ([1d1005d](https://github.com/rash-sh/rash/commit/1d1005dda3b1cca3dad083a85ed7034448adef5c))
- deps: Update clechasseur/rs-clippy-check action to v6.1.0 ([397d23d](https://github.com/rash-sh/rash/commit/397d23d787ae1e9514803560fc2d4292be583e71))
- deps: Update dependency ubuntu to v26 ([faec88d](https://github.com/rash-sh/rash/commit/faec88dd39dd0a88a9e03f13a8c634f276c5faf7))
- deps: Update Rust crate rand to v0.10.3 ([514e7d1](https://github.com/rash-sh/rash/commit/514e7d1b899d82f53c4f3415a4882dc8b78670e2))
- deps: Update pre-commit hook alessandrojcm/commitlint-pre-commit-hook to v9.27.0 ([4f9d039](https://github.com/rash-sh/rash/commit/4f9d039371111975fc9f3ee7dcc30f3588ec1784))
- deps: Update Rust crate redis to v1.7.1 ([2f1bed0](https://github.com/rash-sh/rash/commit/2f1bed0ec68df20f637500fd89ba2e3322a11c5f))
- deps: Update Rust crate serde_with to v3.24.0 ([9d97192](https://github.com/rash-sh/rash/commit/9d97192987b2b374afa033d4cf7cbcf3b9e349e8))
- deps: Update Rust crate aws-sdk-s3 to v1.147.0 - abandoned ([9aa7139](https://github.com/rash-sh/rash/commit/9aa71395c5f4725dd224078a101cb434d6e64984))
- deps: Update Rust crate aws-sdk-s3 to v1.150.0 ([a8346b7](https://github.com/rash-sh/rash/commit/a8346b79de53fdbe6f232ca38e48c8bb290639f5))
- deps: Update Rust crate aws-sdk-s3 to v1.151.0 ([0a7025a](https://github.com/rash-sh/rash/commit/0a7025afac7bab1312bdd148bd7e5336b375e855))
- deps: Update Rust crate aws-sdk-s3 to v1.152.0 ([bc6833e](https://github.com/rash-sh/rash/commit/bc6833e7445f137d0dc750bc5172b09cb5575a51))
- deps: Update rust Docker tag to v1.99.0 ([76efa52](https://github.com/rash-sh/rash/commit/76efa52e37f287ae5bab06a1097e6f9277cfcd6b))
- deps: Update Rust crate libc to v0.2.190 ([27d5c9f](https://github.com/rash-sh/rash/commit/27d5c9f0691c8f63becb8a16ae12eac225e19a88))
- deps: Update Rust crate uuid to v1.27.0 ([e5836a3](https://github.com/rash-sh/rash/commit/e5836a32c1500090dfced6c0bbbf8faa39a43acc))
- deps: Bump rustls from 0.23.41 to 0.23.45 ([21d3b75](https://github.com/rash-sh/rash/commit/21d3b75de2629f96d87b1dd131bf4649fbb8bc6c))
- Improve release script and update release skill ([1c7cf0a](https://github.com/rash-sh/rash/commit/1c7cf0a05c50b05722469f07896fce6e6a26ffe6))

### Refactor

- core: Replace script CLI parser with compiled matcher ([78397cf](https://github.com/rash-sh/rash/commit/78397cfc47de5cc099442ce4eca6788e859d2376))

## [v2.21.0](https://github.com/rash-sh/rash/tree/v2.21.0) - 2026-05-20

### Added

- module: Add shell and auditd modules ([35e8791](https://github.com/rash-sh/rash/commit/35e8791808e3bf8ae4d32228b878d7e2095f2536))
- module: Add kafka_topic, prometheus, and timer modules ([25878bf](https://github.com/rash-sh/rash/commit/25878bf89ef4a9c404ae72f9a4c1fcdc00136bd3))
- module: Add grafana, grafana_dashboard, poweroff, and prometheus_rule modules ([572c16c](https://github.com/rash-sh/rash/commit/572c16c6158abc1188c25098592dd22da7fa500d))
- module: Add homebrew module for macOS package management ([96b4119](https://github.com/rash-sh/rash/commit/96b41198c47696a1128a77861c356b762d0a0bd7))
- modules: Add github_release module for downloading GitHub release assets ([6d14e78](https://github.com/rash-sh/rash/commit/6d14e78299a2ed152a77d073fbb07ba6d28c4051))
- modules: Add lvm_snapshot module for LVM snapshot management ([c98be8c](https://github.com/rash-sh/rash/commit/c98be8cb179a7bb4613e61a06ffacb15ff724460))
- Add cloudflare_dns module for DNS record management ([92c5c4d](https://github.com/rash-sh/rash/commit/92c5c4da90c8083a5b33d616deba910851c401f2))
- Add conntrack module for connection tracking management ([b416267](https://github.com/rash-sh/rash/commit/b41626723cb738c6e6963eccf5b62e2789bf82d5))
- Add mongodb_collection module for MongoDB collection management ([bf873d5](https://github.com/rash-sh/rash/commit/bf873d591a4455a1c9c32cf69ccaddcb8f9862e5))
- Add ethtool module for Ethernet device settings management ([33a05fb](https://github.com/rash-sh/rash/commit/33a05fba7e04afea2a4ca30a312ae70c7b547866))
- Add haproxy module for HAProxy backend management ([806836b](https://github.com/rash-sh/rash/commit/806836b590df6566deb9407764b366075853572c))
- Add cronvar module for cron variable management ([259a35d](https://github.com/rash-sh/rash/commit/259a35dba199b70f1f20f6cdf7d10360f761f848))
- Add sysfs module for sysfs attribute management ([dc3e591](https://github.com/rash-sh/rash/commit/dc3e5913037e45aa2735e823f013c9c050b8dba9))
- Add btrfs module for Btrfs filesystem management ([a14d9ff](https://github.com/rash-sh/rash/commit/a14d9ff58d118b921392d6a133703b6023b18cbc))
- Add mysql_replication module for MySQL replication management ([c369c54](https://github.com/rash-sh/rash/commit/c369c54fc5d426109d915d65f36cfe1efca9f318))
- Add vault_secret module for HashiCorp Vault secret management ([86f511d](https://github.com/rash-sh/rash/commit/86f511d93ae803437dc397574cbaffd34d81ad70))
- Add apt_hold module for Debian package hold management ([4e5cc15](https://github.com/rash-sh/rash/commit/4e5cc15ac5ebff71b9242f40340bfb1b9f958020))
- Add distro_package module for cross-distro package management ([3245298](https://github.com/rash-sh/rash/commit/324529852113cb42dc4da764954753e57744139a))
- Add mongodb_replicaset module for MongoDB replica set management ([8201892](https://github.com/rash-sh/rash/commit/8201892587782fa58cfcf5afb697d583769362f7))
- Add certbot module for Let's Encrypt certificate management ([0ad5cfe](https://github.com/rash-sh/rash/commit/0ad5cfe53fe71ede8faccb6a1d08b9c793156d39))
- Add vault_token module for HashiCorp Vault token management ([e4e9b4d](https://github.com/rash-sh/rash/commit/e4e9b4dffe68bea48d1a5cdec7a5a998811d104e))
- Add smartctl module for SMART disk health monitoring ([0651d0c](https://github.com/rash-sh/rash/commit/0651d0cb1a51b8780ff92c3e996c3374d68e27e3))
- Add netbox_ipam module for NetBox IP address management ([bd3be86](https://github.com/rash-sh/rash/commit/bd3be860b06f4ae13cdf5b5c220fb008a342251f))
- Add networkd module for systemd-networkd configuration ([f2bde30](https://github.com/rash-sh/rash/commit/f2bde302b2c09bbb08825c883050ed2e08480817))
- Add upgrade support to distro_package module ([d0b1183](https://github.com/rash-sh/rash/commit/d0b11832fd6d6bbfd9e4334468cf9741bb0afba8))
- Add nsupdate module for dynamic DNS updates (RFC 2136) ([b553279](https://github.com/rash-sh/rash/commit/b553279cb0ef9d06b5f3bcb0b90d3c572faf10e2))

### Fixed

- Resolve clippy warnings in elasticsearch module ([7159783](https://github.com/rash-sh/rash/commit/7159783b21d3ed624f477e84f722a4df6ae61c31))
- Correct docs module weight overflow causing indexes above 100 to appear under vars ([4a0ecb8](https://github.com/rash-sh/rash/commit/4a0ecb8d1f127485b0fae57075e5d49656a86c3c))
- Handle shallow clones in release script ([9f99b19](https://github.com/rash-sh/rash/commit/9f99b19513acfd2a07416084dce5b0931abfdf62))

### Build

- deps: Update Rust crate aws-config to v1.8.16 ([591b0eb](https://github.com/rash-sh/rash/commit/591b0eb621ad23b0c5388df6b1a968461ebde185))
- deps: Update Rust crate aws-sdk-s3 to v1.130.0 ([c9b36c8](https://github.com/rash-sh/rash/commit/c9b36c8e52c4878815ba3f84ab7344c1e3a81d50))
- deps: Update Rust crate rumqttc to 0.25 ([1bb5f9b](https://github.com/rash-sh/rash/commit/1bb5f9b1936230c39944f6db37052b7975ba4d3a))
- deps: Update clechasseur/rs-clippy-check action to v6 ([8cf9533](https://github.com/rash-sh/rash/commit/8cf953312c52ea8ecff6806bd387ae9281359290))
- deps: Update Rust crate aws-sdk-s3 to v1.131.0 ([f0115c0](https://github.com/rash-sh/rash/commit/f0115c0aa84f2c0c0ad1d669f4d84f967631456d))
- deps: Update Rust crate libc to v0.2.186 ([1a9ea65](https://github.com/rash-sh/rash/commit/1a9ea65795457a6053fd32553e6b650a77d23c76))
- deps: Update clechasseur/rs-clippy-check action to v6.0.3 ([cdb0e16](https://github.com/rash-sh/rash/commit/cdb0e16c78b0188597e479ebf5f86c536f183fac))
- deps: Update Rust crate zip to v8.6.0 ([a500b0a](https://github.com/rash-sh/rash/commit/a500b0af1f0c0fc122ce3a65bb7737a8e9c9bec7))
- deps: Update Rust crate reqwest to v0.13.3 ([1ee1896](https://github.com/rash-sh/rash/commit/1ee18969e522719972ce6f4d12238e0a09357608))
- deps: Update Rust crate rpassword to v7.5.0 ([9d488d4](https://github.com/rash-sh/rash/commit/9d488d42f740c4b83a836ce0178679bac4ad0ebc))
- deps: Update Rust crate rpassword to v7.5.1 ([ac01337](https://github.com/rash-sh/rash/commit/ac01337876d473292cfece817d199283fdd8047b))
- deps: Update pre-commit hook alessandrojcm/commitlint-pre-commit-hook to v9.25.0 ([e764556](https://github.com/rash-sh/rash/commit/e7645569b0b0e300ecdd27dd2f5e2e5f2ed9f411))
- deps: Update Rust crate serde_with to v3.19.0 ([d0537ae](https://github.com/rash-sh/rash/commit/d0537aecc2ef2460cd53b0d916742d6ff5533f3e))
- deps: Update Rust crate redis to v1.2.1 ([2800c69](https://github.com/rash-sh/rash/commit/2800c69169e86758019fe0ac642b50a66b35ee01))
- deps: Update Rust crate rpassword to v7.5.2 ([2a0929f](https://github.com/rash-sh/rash/commit/2a0929f4af840cdc0f0e1d942c4e0b0fd3d6a9b3))
- deps: Update Rust crate ipc-channel to 0.22.0 ([620cecd](https://github.com/rash-sh/rash/commit/620cecd8125c89412bf70105cd6d09d2293ca290))
- deps: Update Rust crate quick-xml to v0.39.3 ([d251455](https://github.com/rash-sh/rash/commit/d251455bdf2992870c2a8162498725c908743357))
- deps: Update Rust crate aws-sdk-s3 to v1.132.0 ([24004fc](https://github.com/rash-sh/rash/commit/24004fc6a8d08c61819125eff41d552aed86e573))
- deps: Update Rust crate quick-xml to v0.39.4 ([091dc7d](https://github.com/rash-sh/rash/commit/091dc7d3b014ddd7c1c83880ee67f01c65de8321))
- deps: Update clechasseur/rs-clippy-check action to v6.0.4 ([b0722ff](https://github.com/rash-sh/rash/commit/b0722ff5540104fd3369d556f548e72735418f80))
- deps: Update Rust crate serde_with to v3.20.0 ([f489061](https://github.com/rash-sh/rash/commit/f489061f13a9153c053e0f525c30a93800513ed3))
- deps: Update Rust crate nix to v0.31.3 ([7aeee1e](https://github.com/rash-sh/rash/commit/7aeee1e84f77300ef5263055e6001ae7b0660256))
- deps: Update Rust crate rcgen to v0.14.8 ([9050160](https://github.com/rash-sh/rash/commit/9050160145389f90bb8d6a6f3751e4c88e4ac7ce))
- deps: Update Rust crate quick-xml to 0.40 ([8efb57d](https://github.com/rash-sh/rash/commit/8efb57d181789dacd2402e5fa94b0c5fc528694c))
- deps: Update Rust crate quick-xml to v0.40.1 ([606fae6](https://github.com/rash-sh/rash/commit/606fae6476485503e7b5125296fc962df83c8a2f))
- deps: Update Rust crate shlex to v2 ([515038d](https://github.com/rash-sh/rash/commit/515038d41c9caa892bee6dad1402c5712ae792e5))
- deps: Update Rust crate shlex to v2.0.1 ([215e607](https://github.com/rash-sh/rash/commit/215e60718ca6162a59d3b2deb11c0c82259d5e83))
- deps: Update Rust crate tar to v0.4.46 ([db04fff](https://github.com/rash-sh/rash/commit/db04fff3180d90411d9571a69052771d89e1f3b1))
- deps: Update mindsers/changelog-reader-action action to v2.3.0 ([b8b0727](https://github.com/rash-sh/rash/commit/b8b07272d27670e10f070937d62f4d86a438006a))
- deps: Update Rust crate mdbook-core to v0.5.3 ([3ce9444](https://github.com/rash-sh/rash/commit/3ce944437ec05d49cc5648e1b3a7d448e700a17d))
- deps: Update Rust crate mdbook-driver to v0.5.3 ([e445bc5](https://github.com/rash-sh/rash/commit/e445bc580b6ad5e2398a4c3771e3f21c9b772e6a))
- deps: Update Rust crate minijinja to v2.20.0 ([e7154da](https://github.com/rash-sh/rash/commit/e7154da28fc8176922f41d56e94e689c3df6520c))

## [v2.20.0](https://github.com/rash-sh/rash/tree/v2.20.0) - 2026-04-20

**Milestone: rash reaches 100 modules!** This release marks a major milestone with over 100 modules available for declarative infrastructure automation, container entrypoints, and IoT device management.

### Added

- dpkg_selections: Add dpkg_selections module for Debian package selections ([8ecb745](https://github.com/rash-sh/rash/commit/8ecb7458fb7ffba05c2b25f50bcc4f96c47e57a6))
- module: Add pids module for process matching ([46861dd](https://github.com/rash-sh/rash/commit/46861ddb322c7e65aa5bfa7a7df9e3ee2b8ce43b))
- module: Add syslog module for system logging ([e3938da](https://github.com/rash-sh/rash/commit/e3938da9b8922374f3b2d8fc23c437344a8bc883))
- module: Add aws_s3 module for S3 object management ([d07dc35](https://github.com/rash-sh/rash/commit/d07dc35a70fdc279ad5d60aa65736e518b9f0c4f))
- module: Add ipaddr module for IP address management ([4d457fb](https://github.com/rash-sh/rash/commit/4d457fb3caaedf7bd2201f609e054f685e8d7e12))
- module: Add replace module for regex pattern replacement ([c186853](https://github.com/rash-sh/rash/commit/c18685349f6bf3921722c84c5657a93f1aa40cd2))
- module: Add ufw module for UFW firewall management ([6e2b528](https://github.com/rash-sh/rash/commit/6e2b5285cc9b4db1cfec55ced2eea56d44e9cb95))
- module: Add swapfile module for swap file management ([4417834](https://github.com/rash-sh/rash/commit/4417834a1fbb2ff61f8a6181172640c147d18b64))
- module: Add docker_info module for Docker system information ([cd66054](https://github.com/rash-sh/rash/commit/cd66054d23d06af9bb21a9b1a4f98f6f853501db))
- module: Add aws_s3 module for S3 object management ([ab646e3](https://github.com/rash-sh/rash/commit/ab646e311a50828480ac0dbab50a55a15a6d3601))
- module: Add wakeonlan module for Wake-on-LAN ([7d48f5e](https://github.com/rash-sh/rash/commit/7d48f5e85e464595284921488fab37e5bb767fba))
- module: Add rclone module for cloud storage sync ([ad63944](https://github.com/rash-sh/rash/commit/ad63944dd659392fc8c64dd3a3bb960491cb1824))
- module: Add sudoers module for sudo configuration management ([26edad3](https://github.com/rash-sh/rash/commit/26edad37eae6236393508f3049a75fdb19575849))
- module: Add docker_volume module for Docker volume management ([ac691f1](https://github.com/rash-sh/rash/commit/ac691f1374690a8038a0b20236b82eb17bcdae1b))
- module: Add iso_extract module for extracting ISO files ([da9cacf](https://github.com/rash-sh/rash/commit/da9cacf66d2981f1a0693fcfb1f5a55c42f17e1a))
- module: Add incus module for Incus/LXD container management ([7e7fdcb](https://github.com/rash-sh/rash/commit/7e7fdcb845bc5808d59779b706b0e069a890cd17))
- module: Add docker_login module for Docker registry authentication ([b218344](https://github.com/rash-sh/rash/commit/b2183448467a6d2fecfc26b2ee959e9b4d162efe))
- module: Add crypttab module for encrypted filesystem management ([5cbcc14](https://github.com/rash-sh/rash/commit/5cbcc14a48748edd3e9650704b6578924c8b9c3e))
- module: Add proxmox module for Proxmox VM management ([ef32015](https://github.com/rash-sh/rash/commit/ef320152a239c1f4aa9e1905f1c85170ced0b362))
- module: Add docker_network module for Docker network management ([bb959a5](https://github.com/rash-sh/rash/commit/bb959a59bb68d80eef49067786725e62003eb204))
- module: Add acl module for file ACL management ([6d6137c](https://github.com/rash-sh/rash/commit/6d6137c329d1536f916bed111838f183ba7a2eab))
- module: Add patch module for applying patch files ([eff7ed1](https://github.com/rash-sh/rash/commit/eff7ed1b5ee0165c912d0a2344fe792316b19015))
- module: Add wireguard module for WireGuard VPN management ([cecd35b](https://github.com/rash-sh/rash/commit/cecd35b366e23a5a713e437fe47171e2121b0166))
- module: Add kubernetes module example and test files ([05c0140](https://github.com/rash-sh/rash/commit/05c014096c16e3d2983a1b5701fdc30feade66aa))
- module: Add supervisor module for Supervisor process management ([27ea7bd](https://github.com/rash-sh/rash/commit/27ea7bdb212245074ff2c49db4ed8d14ba8c0bdb))
- module: Add fetch module for retrieving files ([28ac99a](https://github.com/rash-sh/rash/commit/28ac99a0bb26dfac72d0250f5dbe7f5c4856737b))
- module: Add luks module for encrypted volume management ([c5ab2cd](https://github.com/rash-sh/rash/commit/c5ab2cdd921e0fbb357a59c632b63bc7cd5e866e))
- modules: Add tailscale module for mesh VPN networking ([5865340](https://github.com/rash-sh/rash/commit/5865340a4270ff2dd363202d8c4d933c44da8214))
- proxmox: Add proxmox module for VM/container management ([a2155c8](https://github.com/rash-sh/rash/commit/a2155c8878c7ac3d29657699f3521790c79680bc))
- Add mongodb_db module for MongoDB database management ([4c7d297](https://github.com/rash-sh/rash/commit/4c7d29718a760b73d44a3b2f276d7c77a2e7a9c6))
- Add docker_network module for Docker network management ([e768ad3](https://github.com/rash-sh/rash/commit/e768ad3199014ddf4f9988e855920518ee30e6bc))
- Add postgresql_user module for PostgreSQL user management ([b028ff6](https://github.com/rash-sh/rash/commit/b028ff6aabcf8903e9d242bded448257108eecce))
- Add mysql_user module for MySQL/MariaDB user management ([74f43be](https://github.com/rash-sh/rash/commit/74f43beb33f38b1d4211eff25a15767af97d5ddf))
- Add openrc module for OpenRC service management ([ee3811c](https://github.com/rash-sh/rash/commit/ee3811cc0d22c76e0975b73750d1b72262ef5b21))
- Add sshd_config module for SSH server configuration management ([6db2974](https://github.com/rash-sh/rash/commit/6db297440fa4b04e485f0fa28534e0fc65778283))
- Add nginx module for site configuration management ([b1c69c1](https://github.com/rash-sh/rash/commit/b1c69c1e5bb35f526b01066d92cd4dfd3934684c))
- Add cgroups module for control group resource management ([4f6b658](https://github.com/rash-sh/rash/commit/4f6b6582989666211131343c2f628d5aec8a157c))
- Add restic module for Restic backup management ([454858c](https://github.com/rash-sh/rash/commit/454858c8e504e71d1c9cc2e97667f9e39a34b7b8))
- Add podman module for Podman container management ([59490e7](https://github.com/rash-sh/rash/commit/59490e724da37fc02bb31904a748212da1e978a8))
- Add cloud-init module for cloud/IoT instance initialization ([528fd8d](https://github.com/rash-sh/rash/commit/528fd8d9fd5731854386af93baa47f8cc671c69e))
- Add route module for network routing management ([9c7eaed](https://github.com/rash-sh/rash/commit/9c7eaed7859bdecbd7c1e8918c74be0cee0b52eb))
- Add mysql_query module for MySQL query execution ([a2f4238](https://github.com/rash-sh/rash/commit/a2f4238ec4c78f3487a5bea2d3d405b07960727b))
- Add passwordstore module for pass (password-store) management ([bec788c](https://github.com/rash-sh/rash/commit/bec788cf1d76b030225433f26fea03fb31ad8e4d))
- Add postgresql_query module for PostgreSQL query execution ([406c893](https://github.com/rash-sh/rash/commit/406c89344860a87bf60829dd6018e2877c5a65fa))
- Add borgmatic module for Borg backup management ([f32a629](https://github.com/rash-sh/rash/commit/f32a629f5ef839f811175f0076c914ba9cbab283))
- Add htpasswd module for HTTP Basic Auth password file management ([405a2d5](https://github.com/rash-sh/rash/commit/405a2d56644eab046a857d34d936b67e85b83cc9))
- Add iscsi module for iSCSI storage management ([500eb20](https://github.com/rash-sh/rash/commit/500eb203a94244cbde3f186798ded03160232e6e))
- Add mqtt module for MQTT messaging ([0598218](https://github.com/rash-sh/rash/commit/05982187aca38e86b0dae3505f0e74c424199014))
- Add libvirt module for VM management ([dfe7061](https://github.com/rash-sh/rash/commit/dfe7061fa14e943cded4c2c2b1b82fd2165fdc81))

### Fixed

- async_status: Accept jid as string or number ([5a60a02](https://github.com/rash-sh/rash/commit/5a60a02f5d9b3e53ff12fe47620f980eafd3586c))
- ci: Prevent publish job from running after build failure ([971aaba](https://github.com/rash-sh/rash/commit/971aaba9a3868befabea98f86456dc2d829a295e))
- Make docker_compose.rh executable and add trailing newline ([12a7b10](https://github.com/rash-sh/rash/commit/12a7b10eff5e6088d22c890715a1a65e2c895286))
- Properly set executable bit on docker_compose.rh ([dee18ca](https://github.com/rash-sh/rash/commit/dee18ca9dbfa91cee2541b1517298e186b64d2fa))
- Add proper check_mode handling to docker_compose module ([3eae669](https://github.com/rash-sh/rash/commit/3eae66961ab4007205779421f24e70c590c9b7ab))
- Apply cargo fmt formatting to docker_compose module ([fb29abf](https://github.com/rash-sh/rash/commit/fb29abf2df6aae965ca73b535c2322266d694bf7))
- Verify docker image exists after pull/build operations ([ab6cdad](https://github.com/rash-sh/rash/commit/ab6cdad5ba056bd3f45fcc8620b76e65e685b97c))
- Add retry logic to docker_image tests for race conditions ([9d38334](https://github.com/rash-sh/rash/commit/9d3833420b9ad3764d0c683e310319d080f26485))
- Mark pids tests as Linux-only ([a3239e7](https://github.com/rash-sh/rash/commit/a3239e705f988f68f4e9f05353460cd1016aa4ed))
- Add cfg attribute to unused import on non-Linux platforms ([19a8dfd](https://github.com/rash-sh/rash/commit/19a8dfd7e312ddca587355b2d68e7b0caace627d))

### Build

- deps: Update Rust crate tokio to v1.51.1 ([d1e4824](https://github.com/rash-sh/rash/commit/d1e48244b9ba85c85440cc02fbc4eed5f9c12cf0))
- deps: Update Rust crate rand to v0.10.1 ([dcc9327](https://github.com/rash-sh/rash/commit/dcc9327a59c3c8af9603d9356e3aff09e940e33c))
- deps: Update Rust crate similar to v3.1.0 ([8e1d38c](https://github.com/rash-sh/rash/commit/8e1d38c27fd7a90de4c1b0cd25a02f8f5dfab262))
- deps: Update Rust crate libc to v0.2.185 ([abb395f](https://github.com/rash-sh/rash/commit/abb395f0faf93d24e6e3f63b8e75678a4bf607d5))
- deps: Update softprops/action-gh-release action to v3 ([8563638](https://github.com/rash-sh/rash/commit/85636389a821fcdc8f468fbb5b0721c3c89cc80b))
- deps: Update Rust crate clap to v4.6.1 ([b6cf7e4](https://github.com/rash-sh/rash/commit/b6cf7e4127c107a822190c698f0e4e6bf610d3cd))
- deps: Update Rust crate uuid to v1.23.1 ([f6eee97](https://github.com/rash-sh/rash/commit/f6eee97a2100eaa4c59951702496a9abdf0db227))
- deps: Update rust Docker tag to v1.95.0 ([13a4b05](https://github.com/rash-sh/rash/commit/13a4b0577fc53c0acbf421d46f229f8a0284c1fb))
- deps: Update KSXGitHub/github-actions-deploy-aur action to v4.1.3 ([47c96d2](https://github.com/rash-sh/rash/commit/47c96d27eebf42d1af694587475c6211c746ddc3))
- deps: Update clechasseur/rs-clippy-check action to v6 - abandoned ([622397b](https://github.com/rash-sh/rash/commit/622397bb3b8e26908cd0bde2cbfb23126ad08369))
- deps: Update Rust crate md-5 to 0.11 ([5c250fd](https://github.com/rash-sh/rash/commit/5c250fddcdf221f0dd1770eb9f2e9bae1f236c5b))
- deps: Update Rust crate sha1 to 0.11 ([a12c01c](https://github.com/rash-sh/rash/commit/a12c01cf288653964d5ac619680d55f6486d010e))

## [v2.19.2](https://github.com/rash-sh/rash/tree/v2.19.2) - 2026-04-07

### Fixed

- Correct import ordering in find.rs for rustfmt ([8f1ca6c](https://github.com/rash-sh/rash/commit/8f1ca6c07cf757d76fa399a98c06c7cd8e50dca8))

## [v2.19.1](https://github.com/rash-sh/rash/tree/v2.19.1) - 2026-03-26

### Added

- Add JSON output format support ([ea6ad0e](https://github.com/rash-sh/rash/commit/ea6ad0e6c9a005819368ca1e59fa5e7b5457cbc9))

### Fixed

- Sudo become method now properly handles output format propagation ([1cd52af](https://github.com/rash-sh/rash/commit/1cd52af1b8438eda2b78c87772310649edf1af4d))
- Properly propagate output format to sudo child processes ([4e07982](https://github.com/rash-sh/rash/commit/4e079829b61a3d1fab03459f97d248ef16c9e381))
- Make install-precommit.rh executable ([ff3f25e](https://github.com/rash-sh/rash/commit/ff3f25e95cc3de1a3a6e2bfc805b1230b19fa00b))
- Correct import order in logger.rs ([3f26ddb](https://github.com/rash-sh/rash/commit/3f26ddbccc08abfbb05c0ed1111f602d6d5367e9))

### Build

- deps: Update Rust crate uuid to v1.22.0 ([92e4a2d](https://github.com/rash-sh/rash/commit/92e4a2de24d7134a40697c98519a28cadff91f80))

## [v2.19.0](https://github.com/rash-sh/rash/tree/v2.19.0) - 2026-03-26

### Added

- Add become_method sudo support ([06c3fa3](https://github.com/rash-sh/rash/commit/06c3fa3b7176a5305803673d8d2d8407fd277133))
- Add sudo password support with --ask-become-pass ([7d4d0fa](https://github.com/rash-sh/rash/commit/7d4d0fa8eefff0b58a4ba7d7159611f369a1622b))

### Fixed

- Simplify sudo password handling and fix resource leak ([4f640c7](https://github.com/rash-sh/rash/commit/4f640c7d3b834346b82259c55383f99b137c9fb5))

### Documentation

- Add documentation for become_method and sudo password support ([c404134](https://github.com/rash-sh/rash/commit/c404134aff9bbce993f9edc657a1d1308e81ada7))

### Styling

- Fix clippy warnings instead of suppressing them ([4b04c80](https://github.com/rash-sh/rash/commit/4b04c8023c8ed9f0e098fe18a67c3c7079c3725c))

## [v2.18.3](https://github.com/rash-sh/rash/tree/v2.18.3) - 2026-03-25

### Fixed

- docker: Change LABEL format to `key=value` ([d42e8ba](https://github.com/rash-sh/rash/commit/d42e8bae2774d44eb07259007e602ed488b2a7ac))
- Change docker registry to ghcr.io ([31b5042](https://github.com/rash-sh/rash/commit/31b5042331ac8a95efb3b0dde3d742ddd2d2889a))

## [v2.18.2](https://github.com/rash-sh/rash/tree/v2.18.2) - 2026-03-25

### Fixed

- Skip become in check mode ([99c59ae](https://github.com/rash-sh/rash/commit/99c59aea06b16e0a4a66705b9279d03d291c4773))

## [v2.18.1](https://github.com/rash-sh/rash/tree/v2.18.1) - 2026-03-25

### Added

- book: Add llms.txt generation for llm discoverability ([0421b6d](https://github.com/rash-sh/rash/commit/0421b6d8fabe31859e40a93aff223f76edac13a2))

### Documentation

- Fix modules link in getting started ([2bcc2cc](https://github.com/rash-sh/rash/commit/2bcc2cce95b7476d982fd4d36c54a067f52226f8))
- Add release skill for opencode ([f30c1c6](https://github.com/rash-sh/rash/commit/f30c1c6a8c0557d96c1383abce8251bd38949e40))

### Build

- deps: Update Rust crate clap to v4.6.0 ([80e38b7](https://github.com/rash-sh/rash/commit/80e38b7ebb23be37a0d690422ffc003119a51cca))
- deps: Update Rust crate console to v0.16.3 ([183319e](https://github.com/rash-sh/rash/commit/183319e83222d381dda99ff39483b1ae55ff95cf))
- deps: Update Rust crate serde_with to v3.18.0 ([26d1200](https://github.com/rash-sh/rash/commit/26d12008b05b93ca2aeb412c759b1541ef87a33c))
- deps: Update Rust crate minijinja to v2.18.0 ([3731ee0](https://github.com/rash-sh/rash/commit/3731ee0fbacb2c10651ed3667c94b1ceb289e500))
- deps: Update Rust crate vaultrs to 0.8 ([56b85b5](https://github.com/rash-sh/rash/commit/56b85b51a004c7150604fd92e79625b352b474c6))
- deps: Update Rust crate zip to v8.3.0 ([ceb5e25](https://github.com/rash-sh/rash/commit/ceb5e25ec497f8ccea0e0be353735bae43fc9d70))
- deps: Update Rust crate tar to v0.4.45 ([db18edf](https://github.com/rash-sh/rash/commit/db18edf6cfde940a1e2f62838307353debe6a38d))
- deps: Update Rust crate redis to v1.1.0 ([876f89d](https://github.com/rash-sh/rash/commit/876f89d0aa742095a883add7c4bc2d7cf8d3576e))
- deps: Update Rust crate zip to v8.3.1 ([13d0896](https://github.com/rash-sh/rash/commit/13d0896a83890ee28a13fffa9e4934a38ecefb52))
- deps: Update Rust crate zip to v8.4.0 ([2d3091f](https://github.com/rash-sh/rash/commit/2d3091f5168629c7cda5a2202f5273e6adbfcfe3))
- deps: Update Rust crate env_logger to v0.11.10 ([e9c3b6b](https://github.com/rash-sh/rash/commit/e9c3b6b93b70e68c5cedd88bf1e28553592ca841))
- deps: Bump rustls-webpki from 0.103.9 to 0.103.10 ([9e65720](https://github.com/rash-sh/rash/commit/9e657209ae3e0539be983e9442214dcd387c1aa6))

### Refactor

- book: Improve llms.txt generation maintainability ([3b25023](https://github.com/rash-sh/rash/commit/3b25023f9ae99a85c97c3ca8b74a1d5872b2b479))

## [v2.18.0](https://github.com/rash-sh/rash/tree/v2.18.0) - 2026-03-11

### Added

- copy: Add directory support for src and dest ([e5d575b](https://github.com/rash-sh/rash/commit/e5d575b5bea5a44fdd4697ddb75c3b35465fd107))
- docker_container: Add restarted state and detach parameter ([759982d](https://github.com/rash-sh/rash/commit/759982dc1604294416697c0ca379e51d1e139ea7))
- module: Add stat module for file metadata ([704fc5d](https://github.com/rash-sh/rash/commit/704fc5d3586b1419a60a64e28b6dd5b8c6e086b7))
- module: Add fail module for explicit failure ([3b1291e](https://github.com/rash-sh/rash/commit/3b1291e38c5f1cebfc3d8f91249ae6248fe7be7a))
- module: Add ini_file module for INI configuration management ([1423dd6](https://github.com/rash-sh/rash/commit/1423dd6636274bbb3d7ecf51f6610a5edd3fae1f))
- module: Add slurp module for reading files ([7b1749a](https://github.com/rash-sh/rash/commit/7b1749a2e9087b281c8a88dde45d0d262479c523))
- module: Add archive and unarchive modules for tar/zip extraction ([49d14a9](https://github.com/rash-sh/rash/commit/49d14a96663d5b17e20745e9697fb2cb2763cfed))
- module: Add trace module for ebpf/bpftrace integration ([a3babcc](https://github.com/rash-sh/rash/commit/a3babccc5888fa28b15143b6b181b037dc0de5a1))
- module: Add apk module for alpine package management ([61eb472](https://github.com/rash-sh/rash/commit/61eb472c1e95bad942d70f40e5fe57427f464f37))
- module: Add script module for running script files ([62b4ed1](https://github.com/rash-sh/rash/commit/62b4ed10148e5047cf12ce88f4ff27511d637cc5))
- module: Add integration tests for timezone module ([537a9cf](https://github.com/rash-sh/rash/commit/537a9cf986acc850f79ba34e0153fef00aa3a9c4))
- module: Add synchronize module for rsync operations ([2845f4b](https://github.com/rash-sh/rash/commit/2845f4bfa681b49c24f12e02501ce8e281d80a32))
- module: Add reboot module for system restart management ([6f2d90d](https://github.com/rash-sh/rash/commit/6f2d90d9fc78a655a340f412efde28482df705f6))
- module: Add service module for systemd/init service management ([8742587](https://github.com/rash-sh/rash/commit/874258748a788064da1d066427e4953508fd83ae))
- module: Add pam_limits module for managing Linux PAM limits ([a450239](https://github.com/rash-sh/rash/commit/a4502393013ffe5d62a8173585298976ae99e4d1))
- module: Add interfaces_file module for network interface configuration ([aac0e79](https://github.com/rash-sh/rash/commit/aac0e79a16d52c66559795d2c8a450ec85854b1e))
- module: Add seboolean module for SELinux boolean management ([803ac39](https://github.com/rash-sh/rash/commit/803ac39faf15df90c70380aa0353ebf1af51d7d5))
- module: Add apt module for debian and ubuntu package management ([779e377](https://github.com/rash-sh/rash/commit/779e3771935928f116ea1ae92b8e505847ddcdd2))
- module: Add dnf module for Fedora/RHEL package management ([41e5450](https://github.com/rash-sh/rash/commit/41e54502bb867bfb894d3bf1a214fe925e002ba8))
- module: Add parted module for disk partition management ([11d5635](https://github.com/rash-sh/rash/commit/11d5635ab2c7edc5538913bcce8a58a6ded8498e))
- module: Add lvg module for LVM volume group management ([00a373a](https://github.com/rash-sh/rash/commit/00a373a1b2334c346631907b5b0515db12f9b65e))
- module: Add gpg_key module for GPG key management ([898b0d6](https://github.com/rash-sh/rash/commit/898b0d6fa1b23fbacca3af4a7af1dbce24eebaf8))
- module: Add firewalld module for firewall management ([cc5bea9](https://github.com/rash-sh/rash/commit/cc5bea9fe69b83c42589a232cfd5bb17e26f953f))
- module: Add nmcli module for networkmanager configuration ([4f29c77](https://github.com/rash-sh/rash/commit/4f29c775771cc3979b3068d1bb2be32274c460c6))
- module: Add at module for one-time scheduled jobs ([316e1c1](https://github.com/rash-sh/rash/commit/316e1c125d23f4cac1329c80c137ef894927d57a))
- module: Add filesystem module for filesystem creation ([d5b7b4c](https://github.com/rash-sh/rash/commit/d5b7b4cb3c5a1a6e3ba86c5db102bd7b7c8366bb))
- module: Add alternatives module for managing system alternatives ([d307107](https://github.com/rash-sh/rash/commit/d307107ab51cffb3b76a3ff8c6649a880a224eef))
- module: Add zypper module for openSUSE/SLES package management ([b371643](https://github.com/rash-sh/rash/commit/b3716434b74bde2cd5dd200108c7cdd4d565fa1c))
- module: Add timezone example file ([e814e18](https://github.com/rash-sh/rash/commit/e814e18657afb512798cd9ee76ea0223b4802a55))
- module: Add modprobe module for kernel module management ([6b9f020](https://github.com/rash-sh/rash/commit/6b9f020b31701c1e231fc4713550218163283521))
- module: Add iptables module for firewall rule management ([e55794b](https://github.com/rash-sh/rash/commit/e55794ba5eac81fbd0797e907cbb0bb5f6aff121))
- module: Add lvol module for lvm logical volume management ([65a06df](https://github.com/rash-sh/rash/commit/65a06dfa456e2b6ba55928b5d95bcc5d5400afe6))
- module: Add debconf module for debian package configuration ([17a3608](https://github.com/rash-sh/rash/commit/17a3608317b8f85bbe05733ce42d675c7f3d4c23))
- module: Add debconf module for Debian package configuration ([63bb823](https://github.com/rash-sh/rash/commit/63bb823ad3360c928e7492644c7a317cb7acba04))
- module: Add modprobe module for kernel module management ([33fcc0c](https://github.com/rash-sh/rash/commit/33fcc0caa22f4b4ceb7202dccd3da6dc520e080a))
- module: Add locale module for system locale management ([82636d6](https://github.com/rash-sh/rash/commit/82636d6ec68f2baaa0c6fc58a9b53bbf7e08816c))
- module: Add openssl_privatekey module for SSL private key generation ([2585567](https://github.com/rash-sh/rash/commit/2585567ed3cca89b9b4f205b8dc0d342fca8e022))
- module: Add apt_repository module for APT repository management ([479eca2](https://github.com/rash-sh/rash/commit/479eca25c3386f5f001a3640b39118594bddcbe5))
- module: Add yum_repository module for YUM/DNF repository management ([283c633](https://github.com/rash-sh/rash/commit/283c6338b9516e80a46c945035093432012d6c48))
- module: Add docker_container module for container management ([ff43cbb](https://github.com/rash-sh/rash/commit/ff43cbb8d49cc5227badac25b3f079242c03554b))
- module: Add gem module for Ruby package management ([a385ed5](https://github.com/rash-sh/rash/commit/a385ed53112f44f42fe8b0ffe9b94b5db9044582))
- module: Add kernel_blacklist module for kernel module blacklist ([c66ac52](https://github.com/rash-sh/rash/commit/c66ac52e25000f2fd6dac1089b122690ca26f722))
- module: Add selinux module for SELinux configuration ([511254f](https://github.com/rash-sh/rash/commit/511254fa7d051b8d27075333ea595bccc04b2a4f))
- module: Add cargo module for Rust package management ([0ebffb0](https://github.com/rash-sh/rash/commit/0ebffb0da58d58973393e3c11207e96db99988b2))
- module: Add ping module for connectivity testing ([2637260](https://github.com/rash-sh/rash/commit/2637260449a8a0c6f6e73a2f07abad1c48c1de05))
- module: Add logrotate module for log rotation configuration ([06d2a7d](https://github.com/rash-sh/rash/commit/06d2a7dceb01f4e3392a5e78b2102724f6a14fc1))
- module: Add dmsetup module for device mapper management ([2e38832](https://github.com/rash-sh/rash/commit/2e3883246a31ce2b31dfcdbb1790b900ce4f449c))
- module: Add chroot module for chroot commands ([3725f13](https://github.com/rash-sh/rash/commit/3725f13b28b18169ac8ad26b8ab13be99b0983de))
- module: Add zfs module for ZFS dataset management ([309cd06](https://github.com/rash-sh/rash/commit/309cd06381128341134ee2b6328917b6ca8aac95))
- module: Add debootstrap module for Debian/Ubuntu installation ([252051a](https://github.com/rash-sh/rash/commit/252051abb61f155ec0a81d6404b273129684ad0e))
- module: Add initramfs module for initramfs management ([068d1fe](https://github.com/rash-sh/rash/commit/068d1fe4ff5fd24b69ba12cdba2b5006f09e643f))
- module: Add blkdiscard module for SSD secure erase ([ae9f616](https://github.com/rash-sh/rash/commit/ae9f616144987d1b3cf4b294f3d11232d98409db))
- module: Add npm module for Node.js package management ([8312eff](https://github.com/rash-sh/rash/commit/8312effd80b7a41fe9f14fce18e2cfa883737366))
- module: Add mdadm module for software RAID management ([0231d62](https://github.com/rash-sh/rash/commit/0231d62a47d481a59133fd3eb26b93d56577fffc))
- module: Add composer module for PHP dependency management ([d302f8b](https://github.com/rash-sh/rash/commit/d302f8b0e64ec5d1122c0890580d451c366ce556))
- module: Add postgresql_db module for PostgreSQL database management ([543b42f](https://github.com/rash-sh/rash/commit/543b42fcf0aba6e583d942c19716e829d47f86d5))
- module: Add zpool module for ZFS storage pool management ([d0efa12](https://github.com/rash-sh/rash/commit/d0efa1206e1d4a95a6789bd369ec9219c85a64b2))
- module: Add json_file module for JSON file manipulation ([06553d0](https://github.com/rash-sh/rash/commit/06553d0e8b1bfdb1f56fcf243fd1847a1a19215e))
- module: Add make module for build automation ([27ef2f6](https://github.com/rash-sh/rash/commit/27ef2f6ef539d6bc2911d49f4cef860f72fcc4dc))
- module: Add openssl_csr module for CSR generation ([5768feb](https://github.com/rash-sh/rash/commit/5768feb4da3c424768dfc99f7093b9a753a6fd9c))
- module: Add openssl_certificate module for certificate management ([8ba5e7e](https://github.com/rash-sh/rash/commit/8ba5e7e293b18b5a53d3245766848e535ed8b5f8))
- module: Add dynamic module infrastructure ([cf05bae](https://github.com/rash-sh/rash/commit/cf05baefcaead4c41ca5cac29e2a552d8e224734))
- module: Add netplan module for Ubuntu network configuration ([867b5df](https://github.com/rash-sh/rash/commit/867b5df21ec49783eae94ed8ef15227d73672acd))
- module: Add generic package module for cross-distro package management ([dd035d3](https://github.com/rash-sh/rash/commit/dd035d31373829f925136102e59aa032af50b72f))
- module: Add pause module for execution control ([25be9a0](https://github.com/rash-sh/rash/commit/25be9a0bee8a7078e0f84b8ff803878821d27015))
- modules: Add git module for repository operations ([b806e4a](https://github.com/rash-sh/rash/commit/b806e4ab04f9b30102ccb5281d5b877008472c4e))
- modules: Add timezone module for time configuration ([894c572](https://github.com/rash-sh/rash/commit/894c572c52651c206ee7abfaf19b09d7fef5ae14))
- modules: Add hostname module for system hostname management ([2de0e5c](https://github.com/rash-sh/rash/commit/2de0e5c8c692477c93d17c1e4914e44abc43ad6a))
- modules: Add authorized_key module for SSH key management ([cd5a387](https://github.com/rash-sh/rash/commit/cd5a38761e962df6dbe90b773a65aff508cf2659))
- modules: Add sysctl module for kernel parameters ([123bfc8](https://github.com/rash-sh/rash/commit/123bfc8b60bbb6f5c67fa48d3f1066571a325555))
- task: Add retry/until support for tasks ([91f98e1](https://github.com/rash-sh/rash/commit/91f98e1d4945f4ca5dbbcf8ac8ba4561341a10eb))
- Add wait_for module to wait for tcp port availability ([adad234](https://github.com/rash-sh/rash/commit/adad2346cbbdded37f9bbc519069379e0fff6d7d))
- Add mount module for filesystem mounts ([20f94d9](https://github.com/rash-sh/rash/commit/20f94d966a9c36bccf2f5ce300ac5ff9c9cfc228))
- Add async task execution support ([e02e0ad](https://github.com/rash-sh/rash/commit/e02e0ad6910bfb599ea6dc1b0a02ca8bacc8b0e6))
- Add wipefs module for filesystem signature wiping ([f580dd4](https://github.com/rash-sh/rash/commit/f580dd4475861d1e0e0514c682d4c23cb7d7e2a6))
- Add grub module for bootloader management ([5334da4](https://github.com/rash-sh/rash/commit/5334da4645345bf0466c9315346e4e9b30c8944d))
- Add docker_image module for Docker image management ([8dd1781](https://github.com/rash-sh/rash/commit/8dd17816586f08327fd8f2e75a22a75e8b409b27))
- Add known_hosts module for SSH host key management ([07d1bb1](https://github.com/rash-sh/rash/commit/07d1bb18c928860bd4e522b2dc73f540e4557254))
- Add integration tests for apt and pip modules ([8eb8f78](https://github.com/rash-sh/rash/commit/8eb8f7835d10c3ebcfbe12733394ba522be68029))
- Add rash.check_mode builtin variable ([16429b6](https://github.com/rash-sh/rash/commit/16429b683b774fb146c6426954bf08fa8cb8d2e4))

### Fixed

- book: Add meta module docs and correct weight calculation ([91b49fd](https://github.com/rash-sh/rash/commit/91b49fdf6f69f74457aa016a3e4d53d5f894935b))
- ci: Remove DCO config ([f5742ac](https://github.com/rash-sh/rash/commit/f5742ac0ab9d453352ce6fce3ca1dfee8863cc46))
- command: Support check mode by skipping execution ([490d715](https://github.com/rash-sh/rash/commit/490d715c8ca8f80aaf61c540f4c011f547a89cb6))
- core: Use matching ids for passwd/group files in user tests ([675e008](https://github.com/rash-sh/rash/commit/675e0080702c0276f1855646be24fd41faf301e1))
- core: Use tempfile for truly unique test files ([d84bf9b](https://github.com/rash-sh/rash/commit/d84bf9bf9c043ee212c48e86af11f1dfe71db754))
- core: Check for specific timezone files in tests ([dbc2ffc](https://github.com/rash-sh/rash/commit/dbc2ffc2fb56a5f11cfd8a16ab8615d73fc0b1ac))
- module: Add sgdisk module for GPT partition management ([abf05e7](https://github.com/rash-sh/rash/commit/abf05e70d8765e83e11edcaef41c3a5cd18f40cd))
- module: Add mysql_db module for MySQL/MariaDB database management ([6c85966](https://github.com/rash-sh/rash/commit/6c8596612473655f4fe8813f213a4e7adc111d66))
- module: Add lbu module for Alpine Local Backup ([85e54d3](https://github.com/rash-sh/rash/commit/85e54d3d538690d1d789c84a5f24d7d47cd7df82))
- module: Add expect module for interactive command automation ([d5ceee1](https://github.com/rash-sh/rash/commit/d5ceee14d986cffd47a8c716ec5c653c071137b3))
- module: Add pip module for Python package management ([677355e](https://github.com/rash-sh/rash/commit/677355ee9d0443cbd4165fac958a9f3e25786e3e))
- module: Rebase xml on master to resolve conflicts ([acc42f2](https://github.com/rash-sh/rash/commit/acc42f2f4c7f357829541907c85d219d40df1d2d))
- module: Use time::Duration instead of std::time::Duration ([bf14033](https://github.com/rash-sh/rash/commit/bf14033d9e4bbb40b105b6b062de93a687d9dd94))
- module: Register netplan module in mod.rs ([d097292](https://github.com/rash-sh/rash/commit/d09729211830985308e339fcfd7948fc48093de6))
- modules: Use compatible syntax in ini_file module ([e50916c](https://github.com/rash-sh/rash/commit/e50916c12527a94d3bb0a05905c9edba3c37782a))
- modules: Adopt master formatting for ini_file ([a4d4540](https://github.com/rash-sh/rash/commit/a4d454009359ebe4cec7514d15766bde857c6d09))
- tests: Skip timezone tests when zoneinfo unavailable ([9bda56f](https://github.com/rash-sh/rash/commit/9bda56fa8285713a6880a92acfdfb84ae5566aeb))
- Use u8 buffer for getpwuid_r/getgrgid_r to support aarch64 ([704f0d1](https://github.com/rash-sh/rash/commit/704f0d15d135114c23e0f46b7e890e2f5943973b))
- Resolve rebase conflicts and fix compilation errors ([84a288c](https://github.com/rash-sh/rash/commit/84a288c6bb7b5b84d2e9bd1020f17621fd56bfc2))
- Resolve rebase conflicts and format code ([feb61bb](https://github.com/rash-sh/rash/commit/feb61bbfd12df3ab8d7b1c8ac0443203868127b7))
- Add shebang to ini_file example ([1a2c890](https://github.com/rash-sh/rash/commit/1a2c8905827a754040e31a383d86d9b3f413796f))
- Make ini_file example executable ([b31b064](https://github.com/rash-sh/rash/commit/b31b06450683ecd5bdec43ac1c362c6fa9ca56c2))
- Skip rsync test when rsync is not available ([f71c6d0](https://github.com/rash-sh/rash/commit/f71c6d047ee577160a05e0b012633ee3f2d09db2))
- Exclude apt.rh from test-examples ([af74ac1](https://github.com/rash-sh/rash/commit/af74ac1674d502802cf3712a3054d889825a1c01))
- Make apt example executable ([c6f37a3](https://github.com/rash-sh/rash/commit/c6f37a3f545df137d0623132bc447327b847cbca))
- Exclude timezone.rh from test-examples (requires root) ([c4e2193](https://github.com/rash-sh/rash/commit/c4e2193db0474cbfec8d8a2e97251b4b9a583992))
- Remove duplicate Debconf and Modprobe entries in mod.rs ([c215264](https://github.com/rash-sh/rash/commit/c215264d14e57258838f6db92dce9595f2866896))
- Exclude openssl_privatekey.rs from private key detection ([9f000ba](https://github.com/rash-sh/rash/commit/9f000ba9a40a5594e2e90cbc4e86a8050b84d7bf))
- Make blkdiscard example executable ([e4e8cc8](https://github.com/rash-sh/rash/commit/e4e8cc8709452bace91b08a629840c77794bd381))
- Exclude blkdiscard and mdadm examples from test-examples ([c57d538](https://github.com/rash-sh/rash/commit/c57d5389d474e027815dbe9a475a4d0c06b11423))
- Make mdadm example executable ([ef394c8](https://github.com/rash-sh/rash/commit/ef394c8825979e618acc65ae3e853d792a2af082))
- Update yum_repository module with improved docs and error handling ([bb92820](https://github.com/rash-sh/rash/commit/bb928202d4e30f7de06ee8f7466eff2fb7e379d4))
- Update java_keystore module and resolve conflicts ([4bb6450](https://github.com/rash-sh/rash/commit/4bb64501c5c511fbba5fcff678a64edaa98a8508))
- Update redis module and resolve conflicts ([f4379aa](https://github.com/rash-sh/rash/commit/f4379aa64f9fc754969684e3179df2b58519939e))
- Update openssl_certificate example to match module params ([d816d6b](https://github.com/rash-sh/rash/commit/d816d6b588ac3e75a15df1fa7ed0e86e144906eb))
- Exclude openssl_certificate.rh from test-examples ([550af49](https://github.com/rash-sh/rash/commit/550af49c48973affba01897e58483944ebddd9bc))
- Remove trailing whitespace in docs ([9523bd1](https://github.com/rash-sh/rash/commit/9523bd1e51b61fc53ba4093b27ce7604c46f0b75))
- Update test for minijinja 2.17.0 compatibility ([db9211d](https://github.com/rash-sh/rash/commit/db9211d8d5c9d7e8f597329305851f6819b38e4f))

### Documentation

- Add ini_file module example ([085ce47](https://github.com/rash-sh/rash/commit/085ce470dbd3c4e1530e6984ee52ab96f1d988bf))
- Add VM dev tooling modules analysis for #1340 ([ab861b8](https://github.com/rash-sh/rash/commit/ab861b81523ebb0643017a83f4c75bc88a6f7d5c))
- Update analysis with created issue numbers ([235d73c](https://github.com/rash-sh/rash/commit/235d73c2409eefaeef75ef1e89aec83afe4cfbf2))
- Remove snap from VM dev tooling recommendations ([c99f4f0](https://github.com/rash-sh/rash/commit/c99f4f0cbaa8c9ce0549b7c506c4ece2d01d116c))

### Build

- ci: Automerge patch and minor requests ([81c0a3d](https://github.com/rash-sh/rash/commit/81c0a3d673f3ef1e1655d40cdfe1dea39cb332d6))
- deps: Update Rust crate proc-macro2 to v1.0.106 ([bbacec3](https://github.com/rash-sh/rash/commit/bbacec3bd63cea49483a0250b25ab3c09377b490))
- deps: Update Rust crate quote to v1.0.44 ([2b7d9e6](https://github.com/rash-sh/rash/commit/2b7d9e62d17391feaa1781119bb9b18004fc6d99))
- deps: Update rust Docker tag to v1.93.0 ([debacb8](https://github.com/rash-sh/rash/commit/debacb8214c7bf9826186b50cb5a720a1fd2a6e3))
- deps: Update nix to 0.31 ([8d4296d](https://github.com/rash-sh/rash/commit/8d4296db3f0200df9ca4f06d5a2baf82188e3101))
- deps: Update Rust crate minijinja to v2.15.1 ([23ea372](https://github.com/rash-sh/rash/commit/23ea372e29627712a9addb5aab696dafbd9bb12e))
- deps: Update Rust crate clap to v4.5.55 ([fe3a115](https://github.com/rash-sh/rash/commit/fe3a1155a6519babee00882c56ffae5bcd1b8a27))
- deps: Update Rust crate clap to v4.5.56 ([94a9553](https://github.com/rash-sh/rash/commit/94a95532c9496af7ff086c38c7255dcc7a899d9b))
- deps: Update Rust crate schemars to v1.2.1 ([50e1507](https://github.com/rash-sh/rash/commit/50e15072477ffccd46a4703cd6568f603ccb4ceb))
- deps: Update Rust crate regex to v1.12.3 ([f85b360](https://github.com/rash-sh/rash/commit/f85b360617426ae79af8771cc616d551d2f237fa))
- deps: Update Rust crate clap to v4.5.57 ([7b6880e](https://github.com/rash-sh/rash/commit/7b6880e74c9bc47db523590977f1244b71aefb61))
- deps: Update Rust crate ipc-channel to 0.21.0 ([5f29ab4](https://github.com/rash-sh/rash/commit/5f29ab49ddab9f837c3d77abfd80f4562ca9a3d8))
- deps: Update Rust crate criterion to v0.8.2 ([3d15fb7](https://github.com/rash-sh/rash/commit/3d15fb789e9a72d310932e3e802555f0040c34b6))
- deps: Update Rust crate reqwest to v0.13.2 ([361ab2e](https://github.com/rash-sh/rash/commit/361ab2eba74552478a30beccaa317d216bc177c2))
- deps: Bump bytes from 1.10.1 to 1.11.1 ([7363480](https://github.com/rash-sh/rash/commit/7363480ac1776338673c40f66caf6606a57e7be2))
- deps: Update Rust crate tempfile to v3.25.0 ([8d0233a](https://github.com/rash-sh/rash/commit/8d0233a8ec54ef5ebd6e7c6b06b3bd643b4649f8))
- deps: Update Rust crate clap to v4.5.58 ([708c62f](https://github.com/rash-sh/rash/commit/708c62f1ef907f6ccedd0d378226caad42957b42))
- deps: Update Rust crate env_logger to v0.11.9 ([d289997](https://github.com/rash-sh/rash/commit/d289997f8e96ecd0fe67efd4f56d3ca1f4fe24ae))
- deps: Update Rust crate syn to v2.0.115 ([de6cbf4](https://github.com/rash-sh/rash/commit/de6cbf401efc60a6d245ad440a69fb23b754a1f0))
- deps: Update rust Docker tag to v1.93.1 ([57fa133](https://github.com/rash-sh/rash/commit/57fa1333b9de804f0758c7c37713fdd36974a4b4))
- deps: Bump time from 0.3.43 to 0.3.47 ([307073b](https://github.com/rash-sh/rash/commit/307073ba246bed93e686d091b58ac073071bae72))
- deps: Update Rust crate syn to v2.0.116 ([299449c](https://github.com/rash-sh/rash/commit/299449c890fd2534bee00d2482ac890b251edeb0))
- deps: Update Rust crate clap to v4.5.59 ([09b17ee](https://github.com/rash-sh/rash/commit/09b17ee555162c6734f7debd4a29b367a0510bfe))
- deps: Update Rust crate bzip2 to 0.6 ([df65728](https://github.com/rash-sh/rash/commit/df65728ec3016acb18a42d93ae96552f630117b0))
- deps: Update Rust crate zip to v8 ([4288e6a](https://github.com/rash-sh/rash/commit/4288e6add3bfc6734b2026d57415c07232b95e2c))
- deps: Update Rust crate rand to 0.10 ([738b355](https://github.com/rash-sh/rash/commit/738b35505d9aeae64dfe5a001eb2125f573d2eef))
- deps: Update Rust crate clap to v4.5.60 ([cae4d66](https://github.com/rash-sh/rash/commit/cae4d6683c48525b1503d7aef468d45abb6c692a))
- deps: Update Rust crate syn to v2.0.117 ([b41fb2c](https://github.com/rash-sh/rash/commit/b41fb2cc183543572c5da532c88f4431122a6fc5))
- deps: Update Rust crate minijinja to v2.16.0 ([418ee06](https://github.com/rash-sh/rash/commit/418ee0662d87b45598a7f3c86b30a4c4d4761d7a))
- deps: Update Rust crate clap to v4.5.60 ([16bca3e](https://github.com/rash-sh/rash/commit/16bca3ef1ea3d2d651799701d075a4fedcde2ab7))
- deps: Update Rust crate syn to v2.0.117 ([eadc889](https://github.com/rash-sh/rash/commit/eadc889255147503841dcab550ebe13300c531c9))
- deps: Update Rust crate minijinja to v2.16.0 ([2b482dd](https://github.com/rash-sh/rash/commit/2b482dd29d995aea294a1cf10d3530f294794313))
- deps: Update strum monorepo to 0.28.0 ([7d3447c](https://github.com/rash-sh/rash/commit/7d3447c2a98f7c67f6771da0560e232c6f825b5d))
- deps: Update Rust crate minijinja to v2.16.0 ([082830d](https://github.com/rash-sh/rash/commit/082830d32ed8f2a4b8799e2fc79acce674230f88))
- deps: Update Rust crate chrono to v0.4.44 ([9d69592](https://github.com/rash-sh/rash/commit/9d69592a2b77ee9b394bc715d800f476e400aa52))
- deps: Update Rust crate serde_with to v3.17.0 ([0e72726](https://github.com/rash-sh/rash/commit/0e7272635d41db27373562c6fa248a7db584901b))
- deps: Update Rust crate rcgen to 0.14 ([ee62ec8](https://github.com/rash-sh/rash/commit/ee62ec85ab89751446fb03d0198d24377036cc64))
- deps: Update Rust crate redis to v1 ([ef233f4](https://github.com/rash-sh/rash/commit/ef233f4b3edf80c59c19307572ee6cf1e26a9f01))
- deps: Update Rust crate quick-xml to 0.39 ([d327162](https://github.com/rash-sh/rash/commit/d3271627f2bed779513154aa2fe25f72d5975a35))
- deps: Update GitHub Artifact Actions ([6f6efd3](https://github.com/rash-sh/rash/commit/6f6efd3a141cb3e7a991416b70e6ac00338a3d2e))
- deps: Update Rust crate nix to v0.31.2 ([6bcf3aa](https://github.com/rash-sh/rash/commit/6bcf3aab7032e320cc936e7ac14a763c808605c4))
- deps: Update Rust crate tempfile to v3.26.0 ([521d792](https://github.com/rash-sh/rash/commit/521d792daa60815ff9b9aecc57298c3fd8dbd141))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v42.95.1 ([92110c6](https://github.com/rash-sh/rash/commit/92110c6c4399e25b65ee2c4c4e29af0619d4eda1))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v43 ([f0d04db](https://github.com/rash-sh/rash/commit/f0d04db10ae02c0fd30ad59035de2440f762fa53))
- deps: Update Rust crate zip to v8.2.0 ([f0d9149](https://github.com/rash-sh/rash/commit/f0d91495cd5d002d4e8941b323596c78ba44c96e))
- deps: Update Rust crate tokio to v1.50.0 ([5f8242a](https://github.com/rash-sh/rash/commit/5f8242aa512af0def712f289957eeb89017f01ff))
- deps: Update crazy-max/ghaction-upx action to v4 ([3965e74](https://github.com/rash-sh/rash/commit/3965e747dd40c6292c563a617b10d2fb26dfdaf1))
- deps: Update Rust crate quote to v1.0.45 ([98a2657](https://github.com/rash-sh/rash/commit/98a2657f5db37550734c12e51657bbfb241d9c62))
- deps: Update docker/login-action action to v4 ([0dad8bf](https://github.com/rash-sh/rash/commit/0dad8bf3664fd2363760dfb74dd49e586ff8fbb8))
- deps: Update docker/setup-qemu-action action to v4 ([18a99ed](https://github.com/rash-sh/rash/commit/18a99ed43b404a357209821ee8c22dfc65c4515f))
- deps: Update docker/setup-buildx-action action to v4 ([603ce7a](https://github.com/rash-sh/rash/commit/603ce7a94380f5de5c1e8ebf820571ec4df7a13a))
- deps: Update rust Docker tag to v1.94.0 ([24ab876](https://github.com/rash-sh/rash/commit/24ab8769d841347a0bf95d5e0fc40785b95e3344))
- deps: Update Rust crate libc to v0.2.183 ([ad28cff](https://github.com/rash-sh/rash/commit/ad28cfff61ab59c77feaa9aa116b8d988c0d7685))
- deps: Update Rust crate redis to v1.0.5 ([491d895](https://github.com/rash-sh/rash/commit/491d895d4063a71e3c4c0ef8452a64829514abfc))
- deps: Update Rust crate minijinja to v2.17.0 ([defac80](https://github.com/rash-sh/rash/commit/defac80003ff6288a1566f8c99f06df3e137347c))
- deps: Update Rust crate minijinja to v2.17.1 ([0073c0a](https://github.com/rash-sh/rash/commit/0073c0a8d30c42a639d7ec8b287de4bca383c67a))
- deps: Update Rust crate tempfile to v3.27.0 ([d5d5207](https://github.com/rash-sh/rash/commit/d5d5207408a48f328c5cec25eeb4f650dee31886))
- deps: Bump quinn-proto from 0.11.13 to 0.11.14 ([356f735](https://github.com/rash-sh/rash/commit/356f735d6630d122b60614297ea8a83c01c0409a))

### Refactor

- Merge origin/master and fix conflicts ([fc90c51](https://github.com/rash-sh/rash/commit/fc90c5106554568d36f073e3b88399b863e0a05f))

### Styling

- Fix formatting in stat.rs after rebase ([48cba90](https://github.com/rash-sh/rash/commit/48cba9053e79034aa316cd17deaea8e45a0bfc69))
- Fix formatting in synchronize module ([28ffd08](https://github.com/rash-sh/rash/commit/28ffd08e6da580e39fa3bd718278f6e9f5f44b6f))
- Fix formatting ([69dd09a](https://github.com/rash-sh/rash/commit/69dd09af028447f132d561a60dd4195af6f7dcad))
- Fix import ordering in command module ([e81ca3d](https://github.com/rash-sh/rash/commit/e81ca3d620d82418fe9f9016fba7e1a7d906ca91))

### Testing

- module: Add integration tests for cargo module ([e9787a1](https://github.com/rash-sh/rash/commit/e9787a17b5184849fe941999a4720f377abfdfb4))
- Add integration tests for git module ([ea1173b](https://github.com/rash-sh/rash/commit/ea1173bb54bc9c493b57effdf55f1e61dae30cb7))

### Merge

- Resolve conflicts with upstream/master ([dcd9067](https://github.com/rash-sh/rash/commit/dcd9067f905e46e6c0292aba5a37e43248981e41))

## [v2.17.8](https://github.com/rash-sh/rash/tree/v2.17.8) - 2026-01-20

### Added

- ci: Add FreeBSD release targets ([a4906d5](https://github.com/rash-sh/rash/commit/a4906d5482e478bad5d61d6333744769c0c713d4))

## [v2.17.7](https://github.com/rash-sh/rash/tree/v2.17.7) - 2026-01-20

### Fixed

- deps: Fix reqwest feature name for v0.13 compatibility ([2bc2393](https://github.com/rash-sh/rash/commit/2bc2393f8f88f1e4f79f493bebdbc28bb68a4ccc))

### Build

- deps: Update Rust crate reqwest to 0.13 ([95f3be9](https://github.com/rash-sh/rash/commit/95f3be9e82bb8424a3ebec48081a479fac3ba92f))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v42.84.0 ([f5b00f7](https://github.com/rash-sh/rash/commit/f5b00f7ba7d9aa5d1e397e2085941569c4e4de99))
- deps: Update Rust crate prs-lib to v0.5.7 ([0bd028b](https://github.com/rash-sh/rash/commit/0bd028b75e0607d8006f3d8dc4e043e6048a5659))

## [v2.17.6](https://github.com/rash-sh/rash/tree/v2.17.6) - 2026-01-16

### Fixed

- task: Skip omit values in loop iteration ([280a763](https://github.com/rash-sh/rash/commit/280a763fad4ca5a998e843a28b08dca4a163656d))

### Build

- deps: Update Rust crate schemars to v1.2.0 ([dfe3cbb](https://github.com/rash-sh/rash/commit/dfe3cbbb74aee0309611b8610bc59eb24bee9dbf))
- deps: Update Rust crate serde_json to v1.0.148 ([77b00d1](https://github.com/rash-sh/rash/commit/77b00d14ea75cfdf76a8f8588efe59bd0815919b))
- deps: Update Rust crate proc-macro2 to v1.0.104 ([8cea2fe](https://github.com/rash-sh/rash/commit/8cea2fec752f25b4d17a397848a79bcbd3cd3f6b))
- deps: Update Rust crate syn to v2.0.112 ([e3ec278](https://github.com/rash-sh/rash/commit/e3ec27868df7559eb6e51bfe853b9dff67437a1d))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v42.69.2 ([dc8ffd8](https://github.com/rash-sh/rash/commit/dc8ffd8c103204e3caf706562b9b9b33c646fb4a))
- deps: Update Rust crate clap to v4.5.54 ([4000bdb](https://github.com/rash-sh/rash/commit/4000bdb0a6ee3567abb2f50e1bd9ccbd4d05a9bc))
- deps: Update Rust crate syn to v2.0.113 ([a80bda0](https://github.com/rash-sh/rash/commit/a80bda0984e813938b2a24a0614f20989f5d15d0))
- deps: Update Rust crate proc-macro2 to v1.0.105 ([aed866e](https://github.com/rash-sh/rash/commit/aed866ee6d393ef0bd0c1f757dc6f6f4240b7a20))
- deps: Update Rust crate quote to v1.0.43 ([fa8c671](https://github.com/rash-sh/rash/commit/fa8c6715c4540622d66929e1874ea7320b9f00fb))
- deps: Update Rust crate serde_json to v1.0.149 ([54d9876](https://github.com/rash-sh/rash/commit/54d9876cef83782278294d8410b59e8295e1ad84))
- deps: Update Rust crate syn to v2.0.114 ([ec83012](https://github.com/rash-sh/rash/commit/ec83012ab28138e1a40bf9edf4334a7900d2c029))
- deps: Update Rust crate chrono to v0.4.43 ([f162779](https://github.com/rash-sh/rash/commit/f162779ae5a458c7e5d1007156e2f145ddc79fa9))
- deps: Update Rust crate prs-lib to v0.5.6 ([c82186c](https://github.com/rash-sh/rash/commit/c82186c1a7d696f941c9b4a16b130b24146ec223))
- deps: Update Rust crate tokio to v1.49.0 ([6b0549a](https://github.com/rash-sh/rash/commit/6b0549a5c5f5528bfb2fd1541b7fb6cc7d2dc0c1))
- deps: Update pre-commit hook adrienverge/yamllint to v1.38.0 ([9a548fb](https://github.com/rash-sh/rash/commit/9a548fb11e2908dc364322e9f6a28530b8f38192))
- deps: Update pre-commit hook alessandrojcm/commitlint-pre-commit-hook to v9.24.0 ([5032aa2](https://github.com/rash-sh/rash/commit/5032aa29abaefa8c740c0fdf8f7d9940741287a3))

## [v2.17.5](https://github.com/rash-sh/rash/tree/v2.17.5) - 2025-12-25

### Fixed

- module: Remove output message when no changes in user and group ([ad2e590](https://github.com/rash-sh/rash/commit/ad2e5907e38362bd85c6bb38281d25661af533a5))

## [v2.17.4](https://github.com/rash-sh/rash/tree/v2.17.4) - 2025-12-24

### Build

- ci: Fix release race condition with dedicated publish ([26f4b99](https://github.com/rash-sh/rash/commit/26f4b99a04b13559541fb860e188a5d8db837e02))

## [v2.17.3](https://github.com/rash-sh/rash/tree/v2.17.3) - 2025-12-24

### Added

- jinja: Add minijinja unicode, urlencode and builtins features ([8e9a58d](https://github.com/rash-sh/rash/commit/8e9a58d38585b86ecbed08245fcf75e02551f180))
- module: Add dconf ([433cf6e](https://github.com/rash-sh/rash/commit/433cf6e34ef2be997cd84ba8bd9e7f5a6c29d3ba))
- task: Add environment variable support ([cff2133](https://github.com/rash-sh/rash/commit/cff21339222792af31aeea20f3000fc5ef351677))

### Fixed

- module: Handle symlinks in copy module ([ca13add](https://github.com/rash-sh/rash/commit/ca13add368c76b024464b5e8d1dc0cbaabc12764))
- module: Skip usermod when appending groups user already has in user module ([f5decda](https://github.com/rash-sh/rash/commit/f5decdad2a63490d1d4bbcf86b2762ff2234b4d8))
- Ensure CHANGELOG commit IDs are correct on release process ([4ee202d](https://github.com/rash-sh/rash/commit/4ee202d35edd24acf74c30d2b4bf9dda5250d303))
- Make clippy happy ([87e6d8b](https://github.com/rash-sh/rash/commit/87e6d8b37028219182c0303da80998e56e157efd))

### Documentation

- Add comprehensive CLI reference documentation ([e389d71](https://github.com/rash-sh/rash/commit/e389d71b1b9f2bf21b883fdedf0707c9f27be2f3))

### Build

- deps: Update Rust crate syn to v2.0.109 ([0071d14](https://github.com/rash-sh/rash/commit/0071d1424219a482490e594cd41f7077e90f2dc5))
- deps: Update Rust crate schemars to v1.1.0 ([70923d6](https://github.com/rash-sh/rash/commit/70923d6634ae7ae75012108755b72464bb0e2c5c))
- deps: Update Rust crate quote to v1.0.42 ([f7b3246](https://github.com/rash-sh/rash/commit/f7b3246aaea712c8147d18763c07d5f3b14c196a))
- deps: Update Rust crate syn to v2.0.110 ([3ad6cd6](https://github.com/rash-sh/rash/commit/3ad6cd602871d6f23a8f7be08389cc01c94d872c))
- deps: Update rust Docker tag to v1.91.1 ([cac9fb2](https://github.com/rash-sh/rash/commit/cac9fb2ea2a654ce35e657267d7f413871f518cb))
- deps: Update Rust crate clap to v4.5.52 ([594b37b](https://github.com/rash-sh/rash/commit/594b37b653fb20b68c1056d09d9a326b0a39983e))
- deps: Update Rust crate serde_with to v3.16.0 ([5948636](https://github.com/rash-sh/rash/commit/594863645fe9705e704e13fa8d10eac8323b108a))
- deps: Upgrade mdbook to 0.5 ([eb89556](https://github.com/rash-sh/rash/commit/eb895563c2f1ca458057f693995de340790fa57a))
- deps: Update Rust crate clap to v4.5.53 ([3661f5e](https://github.com/rash-sh/rash/commit/3661f5ec8e63d3a6faf9df3e247423447e0b6f26))
- deps: Update actions/checkout action to v6 ([95e1d47](https://github.com/rash-sh/rash/commit/95e1d477ebdc9768c20fb4931a79d3e756d0a7e5))
- deps: Update Rust crate syn to v2.0.111 ([9f63991](https://github.com/rash-sh/rash/commit/9f639910a2b1b60534a34b1ac03af836eeed3d72))
- deps: Update Rust crate serde_with to v3.16.1 ([22851f6](https://github.com/rash-sh/rash/commit/22851f6e3dd79f47cf53b97ae36ccbe110660996))
- deps: Update Rust crate minijinja to v2.13.0 ([1853875](https://github.com/rash-sh/rash/commit/185387553376a0df58fbd9f75a24ae0596adcc1b))
- deps: Update Rust crate criterion to 0.8.0 ([7fbe8cd](https://github.com/rash-sh/rash/commit/7fbe8cd9a85c0494a6623d3357a7c18192ac3575))
- deps: Update Rust crate byte-unit to v5.2.0 ([2b0595b](https://github.com/rash-sh/rash/commit/2b0595bfb4c5fda73afb6499cb17f1f753772664))
- deps: Update Rust crate mdbook-driver to v0.5.1 ([6781027](https://github.com/rash-sh/rash/commit/6781027e9ebfa2ba58150d76fa944d354f425c52))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v42 ([a609c07](https://github.com/rash-sh/rash/commit/a609c07eb36913df97665ce2302199ec6fcd42d3))
- deps: Update Rust crate reqwest to v0.12.25 ([1d9d5a5](https://github.com/rash-sh/rash/commit/1d9d5a5eae0c6d92ebcf880618ae8dd55bc65f8d))
- deps: Update Rust crate criterion to v0.8.1 ([2c3abf5](https://github.com/rash-sh/rash/commit/2c3abf5fb4294a1c85092c664f01d0742e646d1a))
- deps: Update Rust crate log to v0.4.29 ([c1fc352](https://github.com/rash-sh/rash/commit/c1fc352185c826ff899cd9a69ead5ee818e2541f))
- deps: Update rust Docker tag to v1.92.0 ([94829a3](https://github.com/rash-sh/rash/commit/94829a3768bb165981dab59a83f9f39d33473f97))
- deps: Update actions/cache action to v5 ([4f41923](https://github.com/rash-sh/rash/commit/4f41923d16e5c8f88ded9739598c652736e07223))
- deps: Update Rust crate mdbook-driver to v0.5.2 ([76c4612](https://github.com/rash-sh/rash/commit/76c46124e82efedaeb7022551b007a9abecbfb65))
- deps: Update Rust crate minijinja to v2.14.0 ([0ffcca2](https://github.com/rash-sh/rash/commit/0ffcca27cae72ef898baf3bcea79a4b38f30d41b))
- deps: Update Rust crate reqwest to v0.12.26 ([4c6e9ca](https://github.com/rash-sh/rash/commit/4c6e9caa07874d31f3f353836c429357d2038c04))
- deps: Update Rust crate console to v0.16.2 ([31e19e7](https://github.com/rash-sh/rash/commit/31e19e715e3eb9377ee9e212da4d701f047249be))
- deps: Update Rust crate serde_json to v1.0.146 ([df37a23](https://github.com/rash-sh/rash/commit/df37a23d2511c978d94cbb9a8c5ea57a099e34ed))
- deps: Update Rust crate serde_json to v1.0.147 ([6a99218](https://github.com/rash-sh/rash/commit/6a992186193d02c63d810815ab7d1ab608677fb5))
- deps: Update Rust crate tempfile to v3.24.0 ([4e161ce](https://github.com/rash-sh/rash/commit/4e161ce5e073a8dc9a65ce2c427a346cae07a48c))
- deps: Update Rust crate reqwest to v0.12.28 ([c625710](https://github.com/rash-sh/rash/commit/c625710b0e6c9a36e3a8d5a4a306f29bb8012b3b))

## [v2.17.2](https://github.com/rash-sh/rash/tree/v2.17.2) - 2025-11-02

### Documentation

- Remove unnecessary changelog header and intro to avoid repetition ([066b822](https://github.com/rash-sh/rash/commit/066b822874912deded2aeaff625564ae39d5e487))
- Fix weights for correct TOC rendering ([5b70763](https://github.com/rash-sh/rash/commit/5b707634a01051a313eca5dfe21d04874c5ea3eb))

## [v2.17.1](https://github.com/rash-sh/rash/tree/v2.17.1) - 2025-11-02

### Fixed

- ci: Re-enable integration tests for MacOS ([398f9bd](https://github.com/rash-sh/rash/commit/398f9bd1259550657afc4ff82c874d202dbefb01))

## [v2.17.0](https://github.com/rash-sh/rash/tree/v2.17.0) - 2025-11-02

### Added

- module: Add user ([73b1cdf](https://github.com/rash-sh/rash/commit/73b1cdf2c661f81e8ce248cf046a58d14c5da133))
- module: Add group ([cd87762](https://github.com/rash-sh/rash/commit/cd8776260a7529f571b295e2648c42c3a441762e))

### Fixed

- task: Remove sum logic for number fields in var merge ([5f0cb7e](https://github.com/rash-sh/rash/commit/5f0cb7e1400ef4e5bdbdeeb98de67ea3614c4805))

### Documentation

- module: Add chars `%^?` to match regex in include_docs ([fed4e2f](https://github.com/rash-sh/rash/commit/fed4e2f6dbd0dea53a0241c0257bbf2e423c5bac))
- Add commit ID links in CHANGELOG.md ([1289df2](https://github.com/rash-sh/rash/commit/1289df296784b4531d019bb109fc0ac7f1548064))

### Build

- ci: Change Apple build to arm64 and update to macos-15 ([e87238a](https://github.com/rash-sh/rash/commit/e87238a08e2f3d027446cfa0c8085ba238048f5d))
  - **BREAKING**: Apple x86_64 binary is deprecated.
- deps: Update Rust crate tokio to v1.48.0 ([9253965](https://github.com/rash-sh/rash/commit/9253965fc1aafcc7151c7b3e97e1f5012fd8de87))
- deps: Update Rust crate reqwest to v0.12.24 ([88a4047](https://github.com/rash-sh/rash/commit/88a40475e53cb6f2a4a1088b76b753036c48b62a))
- deps: Update Rust crate ignore to v0.4.24 ([5b02011](https://github.com/rash-sh/rash/commit/5b020118dc506e224cd0b47cc143c336d41fd0a8))
- deps: Update Rust crate syn to v2.0.107 ([e88e7d1](https://github.com/rash-sh/rash/commit/e88e7d1f912af820338c728cf7dd3857efb99e41))
- deps: Update Rust crate clap to v4.5.50 ([8aae268](https://github.com/rash-sh/rash/commit/8aae2687ddb680b64a46e7097260cab0b4f81212))
- deps: Update Rust crate serde_with to v3.15.1 ([1231b26](https://github.com/rash-sh/rash/commit/1231b2676142e6f308e4aeb538514f244232dc61))
- deps: Update Rust crate syn to v2.0.108 ([00835aa](https://github.com/rash-sh/rash/commit/00835aac5b6c531e4dedd8c5f8bc3f53318c0cbf))
- deps: Update Rust crate proc-macro2 to v1.0.102 ([c330722](https://github.com/rash-sh/rash/commit/c3307225c46d46efd9c44035b87909a023c6ed0e))
- deps: Update Rust crate proc-macro2 to v1.0.103 ([13c8a2e](https://github.com/rash-sh/rash/commit/13c8a2e9660c8dea2da8b720b2dac68c5f8aa151))
- deps: Update Rust crate clap to v4.5.51 ([e646bca](https://github.com/rash-sh/rash/commit/e646bca2f6e030887be2415dc5eca71ffcfc0a91))
- deps: Update Rust crate ignore to v0.4.25 ([29777d9](https://github.com/rash-sh/rash/commit/29777d9ba2a9f04a26dde36a754c408f3d2069a6))
- deps: Update rust Docker tag to v1.91.0 ([7c58d08](https://github.com/rash-sh/rash/commit/7c58d0899a5cf380590a27ac83690e0d9d22da58))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v41.168.1 ([27100f9](https://github.com/rash-sh/rash/commit/27100f95a47cffeb74ed02cd8a20dac6b05bbeef))
- deps: Update Rust crate prs-lib to v0.5.5 ([ff4bf4e](https://github.com/rash-sh/rash/commit/ff4bf4e4d52aa2ecb9b693c35bb3fd917ed583a6))
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v41.168.3 ([39405b6](https://github.com/rash-sh/rash/commit/39405b63c14c40c111f268a876bac404f2128e9f))

## [v2.16.2](https://github.com/rash-sh/rash/tree/v2.16.2) - 2025-10-13

### Fixed

- ci: Add fmt and clippy for build tests
- Make clippy 1.89 happy
- Make clippy 1.90 happy

### Documentation

- Add copilot instructions

### Build

- ci: Fix cargo login token
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v40.62.1
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v41
- deps: Update Rust crate schemars to v1.0.4
- deps: Update Rust crate clap to v4.5.41
- deps: Update Rust crate serde_json to v1.0.141
- deps: Update Rust crate rand to v0.9.2
- deps: Update Rust crate reqwest to v0.12.22
- deps: Update Rust crate serde_with to v3.14.0
- deps: Update Rust crate tokio to v1.46.1
- deps: Update Rust crate mdbook to v0.4.52
- deps: Update strum monorepo to v0.27.2
- deps: Update Rust crate criterion to 0.7.0
- deps: Update Rust crate tokio to v1.47.0
- deps: Update Rust crate ipc-channel to v0.20.1
- deps: Update Rust crate clap to v4.5.42
- deps: Update Rust crate serde_json to v1.0.142
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v41.43.0
- deps: Update Rust crate tokio to v1.47.1
- deps: Update Rust crate clap to v4.5.43
- deps: Update Rust crate clap to v4.5.44
- deps: Update Rust crate proc-macro2 to v1.0.97
- deps: Update Rust crate clap to v4.5.45
- deps: Bump slab from 0.4.10 to 0.4.11
- deps: Update Rust crate reqwest to v0.12.23
- deps: Update actions/checkout action to v5
- deps: Update pre-commit hook pre-commit/pre-commit-hooks to v6
- deps: Update rust Docker tag to v1.89.0
- deps: Update Rust crate syn to v2.0.105
- deps: Update Rust crate syn to v2.0.106
- deps: Update Rust crate proc-macro2 to v1.0.98
- deps: Update Rust crate proc-macro2 to v1.0.101
- deps: Update Rust crate serde_json to v1.0.143
- deps: Update Rust crate prs-lib to v0.5.3
- deps: Update Rust crate tempfile to v3.21.0
- deps: Update Rust crate minijinja to v2.12.0
- deps: Update Rust crate regex to v1.11.2
- deps: Update Rust crate clap to v4.5.46
- deps: Update Rust crate clap to v4.5.47
- deps: Update Rust crate log to v0.4.28
- deps: Update actions/setup-python action to v6
- deps: Update clechasseur/rs-clippy-check action to v5
- deps: Update Rust crate tempfile to v3.22.0
- deps: Update Rust crate chrono to v0.4.42
- deps: Update Rust crate console to v0.16.1
- deps: Update Rust crate prs-lib to v0.5.4
- deps: Update Cargo.lock
- deps: Update Rust crate serde to v1.0.220
- deps: Update Rust crate serde_json to v1.0.144
- deps: Update Rust crate serde to v1.0.221
- deps: Update Rust crate semver to v1.0.27
- deps: Update Rust crate serde_json to v1.0.145
- deps: Update Rust crate serde to v1.0.223
- deps: Update Rust crate serde to v1.0.224
- deps: Update Rust crate serde to v1.0.225
- deps: Update Rust crate ipc-channel to v0.20.2
- deps: Update rust Docker tag to v1.90.0
- deps: Update Rust crate clap to v4.5.48
- deps: Update Rust crate serde_with to v3.14.1
- deps: Update Rust crate serde to v1.0.226
- deps: Update Rust crate regex to v1.11.3
- deps: Update Rust crate tempfile to v3.23.0
- deps: Update pre-commit hook alessandrojcm/commitlint-pre-commit-hook to v9.23.0
- deps: Update Rust crate serde to v1.0.228
- deps: Update Rust crate quote to v1.0.41
- deps: Update Rust crate serde_with to v3.15.0
- deps: Update Rust crate regex to v1.12.1
- deps: Update Rust crate clap to v4.5.49
- deps: Update Rust crate regex to v1.12.2

## [v2.16.1](https://github.com/rash-sh/rash/tree/v2.16.1) - 2025-06-30

### Fixed

- module: Improve cmd error and remove Pacman executable detection
- Cargo clippy errors 1.88

### Build

- deps: Update Rust crate schemars to v1.0.3
- deps: Update rust Docker tag to v1.88.0
- deps: Update Rust crate console to 0.16
- deps: Update Rust crate minijinja to v2.11.0

## [v2.16.0](https://github.com/rash-sh/rash/tree/v2.16.0) - 2025-06-25

### Added

- module: Add dereference param to copy

### Fixed

- module: Improve error message on exec not found for pacman module

### Documentation

- ci: Replace master with latest on pages

### Build

- core: Replace serde-yaml with serde-norway
- deps: Update Rust crate syn to v2.0.104
- deps: Update Rust crate schemars to v1
- deps: Fix schemars import on rash_derive
- deps: Update Rust crate schemars to v1.0.1

## [v2.15.0](https://github.com/rash-sh/rash/tree/v2.15.0) - 2025-06-19

### Added

- lookup: Add password
- lookup: Add pipe
- lookup: Add vault
- lookup: Add file

### Fixed

- jinja: Render for invalid string

### Build

- deps: Update Rust crate rand to 0.9

### Refactor

- core: Remove term_size dependency

## [v2.14.2](https://github.com/rash-sh/rash/tree/v2.14.2) - 2025-06-17

### Fixed

- core: Keep `vars` scoped to block execution
- jinja: Improve error message on error

## [v2.14.1](https://github.com/rash-sh/rash/tree/v2.14.1) - 2025-06-16

### Fixed

- module: Propagate variables to parent scope in module block
- task: Render name for `always` and `rescue` tasks

### Build

- ci: Fix package URL on AUR description and use uri module
- ci: Auto update pre-commit once a month automatically
- deps: Update Rust crate sha2 to v0.10.9
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v40.57.1
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v40.59.0

### Testing

- ci: Skip Rust hooks on pre-commit workflow
- ci: Deprecate commitlint workflow
- ci: Remove uri and get_url examples
- module: Simplify httpbin.org dependand examples

## [v2.14.0](https://github.com/rash-sh/rash/tree/v2.14.0) - 2025-06-15

### Added

- module: Add uri module
- module: Add get_url module

## [v2.13.0](https://github.com/rash-sh/rash/tree/v2.13.0) - 2025-06-15

### Added

- ci: Add pre-commit and deprecate cargo-husky
- module: Add lineinfile

### Fixed

- module: Show diff on permissions change for copy module

### Documentation

- Update concept map
- Fix changelog of v2.12.0

### Build

- deps: Update Rust crate ipc-channel to v0.20.0
- deps: Update pre-commit hook renovatebot/pre-commit-hooks to v40.56.3

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v2.12.0](https://github.com/rash-sh/rash/tree/v2.12.0) - 2025-06-15

### Added

- task: Add block module
- task: Add `always` and `rescue` attributes

### Fixed

- module: Make clearer messages on diff for systemd module

### Documentation

- task: Add always and rescue attributes with examples

## [v2.11.0](https://github.com/rash-sh/rash/tree/v2.11.0) - 2025-06-15

### Added

- module: Add systemd

## [v2.10.0](https://github.com/rash-sh/rash/tree/v2.10.0) - 2025-06-15

### Added

- module: Add setup module for loading variables from config files

### Build

- deps: Update Rust crate tempfile to v3.20.0
- deps: Update Rust crate mdbook to v0.4.51
- deps: Update Rust crate schemars to 0.9
- deps: Update Rust crate clap to v4.5.40
- deps: Update Rust crate syn to v2.0.102
- deps: Update Rust crate syn to v2.0.103
- deps: Update Rust crate serde_with to v3.13.0

## [v2.9.12](https://github.com/rash-sh/rash/tree/v2.9.12) - 2025-06-08

### Fixed

- task: Include task vars on module exec

### Documentation

- Fix index ref in Rash book

### Build

- deps: Update Rust crate nix to 0.30
- deps: Update Rust crate nix to v0.30.1
- deps: Update Rust crate minijinja to v2.10.1
- deps: Update Rust crate minijinja to v2.10.2
- deps: Update Rust crate clap to v4.5.38
- deps: Update rust Docker tag to v1.87.0
- deps: Update Rust crate criterion to 0.6.0
- deps: Update Rust crate clap to v4.5.39
- Update nix package to 0.30 and Cargo.lock

## [v2.9.11](https://github.com/rash-sh/rash/tree/v2.9.11) - 2025-04-30

### Documentation

- Revert rename index to introduction

### Build

- deps: Update Rust crate chrono to v0.4.41

## [v2.9.10](https://github.com/rash-sh/rash/tree/v2.9.10) - 2025-04-27

### Documentation

- Rename index to introduction

### Build

- ci: Migrate config renovate.json5
- ci: Update ubuntu runners
- deps: Update rust Docker tag to v1.86.0
- deps: Update Rust crate clap to v4.5.36
- deps: Bump crossbeam-channel from 0.5.13 to 0.5.15
- deps: Update Rust crate clap to v4.5.37
- deps: Update Rust crate proc-macro2 to v1.0.95
- deps: Update Rust crate syn to v2.0.101
- Update `ipc-channel` to `82f6c49`

### Testing

- ci: Remove body max line length limitation in commitlint

## [v2.9.9](https://github.com/rash-sh/rash/tree/v2.9.9) - 2025-04-01

### Build

- ci: Fix curl rash installation
- deps: Update Rust crate mdbook to v0.4.48
- deps: Update Rust crate env_logger to v0.11.8

## [v2.9.8](https://github.com/rash-sh/rash/tree/v2.9.8) - 2025-04-01

### Build

- ci: Add sha256sum to release binaries
- ci: Add AUR bin package
- ci: Fix sha256 calc on macOs and add them to gitignore
- deps: Update Rust crate minijinja to v2.9.0
- deps: Update Rust crate clap to v4.5.35

### Refactor

- ci: Format YAML

## [v2.9.7](https://github.com/rash-sh/rash/tree/v2.9.7) - 2025-03-26

### Fixed

- core: Add hashset in expand_usages to avoid re-analyzing candidates
- core: Allow targets and option params with `=` in docopt

### Documentation

- Update README with basic example

### Build

- deps: Update Rust crate log to v0.4.27

## [v2.9.6](https://github.com/rash-sh/rash/tree/v2.9.6) - 2025-03-25

### Fixed

- core: Improve docopt parsing performance pruning option usages
- core: Replace smallest regex by ordering matches in docopt
- core: Support option params with `=` in docopt

### Documentation

- core: Fix options usage and add a test

### Testing

- core: Replace `.py` with `.rh` in docopt

## [v2.9.5](https://github.com/rash-sh/rash/tree/v2.9.5) - 2025-03-23

### Fixed

- core: Change iter to VecDeque to avoid stack overflow calc usages

## [v2.9.4](https://github.com/rash-sh/rash/tree/v2.9.4) - 2025-03-22

### Fixed

- core: Docopt args replace `-` with `_` in vars

## [v2.9.3](https://github.com/rash-sh/rash/tree/v2.9.3) - 2025-03-20

### Fixed

- core: Docopt edge cases with multiple options and commands
- core: Now docopt positional arguments in uppercase are supported

### Documentation

- core: Enhance docopt section with examples and clarifications

### Build

- deps: Update rust Docker tag to v1.85.1
- deps: Update Rust crate tempfile to v3.19.1

## [v2.9.2](https://github.com/rash-sh/rash/tree/v2.9.2) - 2025-03-18

### Fixed

- core: Fixes docopt command that contains dashes

### Build

- core: Update to 2024 edition
- deps: Update Rust crate clap to v4.5.29
- deps: Update Rust crate tempfile to v3.17.1
- deps: Update Rust crate clap to v4.5.30
- deps: Update strum monorepo to v0.27.1
- deps: Update Rust crate mdbook to v0.4.45
- deps: Update KSXGitHub/github-actions-deploy-aur action to v4
- deps: Update Rust crate serde_json to v1.0.139
- deps: Update Rust crate serde to v1.0.218
- deps: Update Rust crate clap to v4.5.31
- deps: Update Rust crate proc-macro2 to v1.0.94
- deps: Update Rust crate serde_json to v1.0.140
- deps: Update Rust crate quote to v1.0.39
- deps: Update Rust crate syn to v2.0.99
- deps: Update Rust crate semver to v1.0.26
- deps: Update Rust crate log to v0.4.26
- deps: Update Rust crate schemars to v0.8.22
- deps: Update Rust crate chrono to v0.4.40
- deps: Update Rust crate console to v0.15.11
- deps: Update Rust crate minijinja to v2.8.0
- deps: Update Rust crate tempfile to v3.18.0
- deps: Update Rust crate serde to v1.0.219
- deps: Update Rust crate syn to v2.0.100
- deps: Update Rust crate clap to v4.5.32
- deps: Update Rust crate quote to v1.0.40
- deps: Update Rust crate mdbook to v0.4.47
- deps: Update Rust crate env_logger to v0.11.7
- deps: Update Rust crate tempfile to v3.19.0
- deps: Update rust Docker tag to v1.85.0

## [v2.9.1](https://github.com/rash-sh/rash/tree/v2.9.1) - 2025-02-09

### Fixed

- ci: Clean `release.sh` duplicated steps
- Cargo clippy errors

### Documentation

- lookup: Update find example with new minijinja sintax

### Build

- ci: Use mdbook version from `Cargo.lock`
- ci: Disables concurrent builds in pages deploy
- deps: Update Rust crate clap to v4.5.21
- deps: Update Rust crate serde_json to v1.0.133
- deps: Update Rust crate byte-unit to v5.1.6
- deps: Update Rust crate mdbook to v0.4.42
- deps: Update Rust crate serde to v1.0.215
- deps: Update Rust crate syn to v2.0.87
- deps: Update Rust crate tempfile to v3.14.0
- deps: Update Rust crate prs-lib to v0.5.2
- deps: Update Rust crate syn to v2.0.89
- deps: Update Rust crate proc-macro2 to v1.0.92
- deps: Update Rust crate mdbook to v0.4.43
- deps: Update Rust crate syn to v2.0.90
- deps: Update rust Docker tag to v1.83.0
- deps: Update Rust crate clap to v4.5.22
- deps: Update Rust crate clap to v4.5.23
- deps: Update Rust crate serde to v1.0.216
- deps: Update Rust crate chrono to v0.4.39
- deps: Update Rust crate semver to v1.0.24
- deps: Update Rust crate fern to v0.7.1
- deps: Update Rust crate console to v0.15.10
- deps: Update wagoid/commitlint-github-action action to v6.2.0
- deps: Update Rust crate serde_json to v1.0.134
- deps: Update Rust crate syn to v2.0.91
- deps: Update Rust crate quote to v1.0.38
- deps: Update Rust crate syn to v2.0.92
- deps: Update Rust crate serde to v1.0.217
- deps: Update Rust crate syn to v2.0.93
- deps: Update Rust crate syn to v2.0.94
- deps: Update Rust crate syn to v2.0.95
- deps: Update Rust crate serde_json to v1.0.135
- deps: Update Rust crate clap to v4.5.24
- deps: Update Rust crate minijinja to v2.6.0
- deps: Update Rust crate clap to v4.5.26
- deps: Update Rust crate syn to v2.0.96
- deps: Update Rust crate proc-macro2 to v1.0.93
- deps: Update Rust crate env_logger to v0.11.6
- deps: Update Rust crate serde_with to v3.12.0
- deps: Update Rust crate itertools to 0.14
- deps: Update Rust crate tempfile to v3.15.0
- deps: Update rust Docker tag to v1.84.0
- deps: Update clechasseur/rs-clippy-check action to v4
- deps: Update wagoid/commitlint-github-action action to v6.2.1
- deps: Update Rust crate serde_json to v1.0.136
- deps: Update Rust crate semver to v1.0.25
- deps: Update Rust crate serde_json to v1.0.137
- deps: Update Rust crate clap to v4.5.27
- deps: Update Rust crate log to v0.4.25
- deps: Update Rust crate similar to v2.7.0
- deps: Update Rust crate serde_json to v1.0.138
- deps: Update rust Docker tag to v1.84.1
- deps: Update Rust crate syn to v2.0.97
- deps: Update Rust crate syn to v2.0.98
- deps: Update Rust crate clap to v4.5.28
- Compile just rash bin in make target build and release
- Filter rash binary in AUR packages

### Refactor

- derive: Simplify returns with `.into()` method
- derive: Remove dead code imports
- derive: Reuse imports

## [v2.9.0](https://github.com/rash-sh/rash/tree/v2.9.0) - 2024-11-11

### Build

- ci: Change images to GitHub registry
- deps: Update Rust crate minijinja to v2.5.0
  - Added a `lines` filter to split a string into lines.
  - Added the missing `string` filter from Jinja2. mitsuhiko/minijinja#617
  - and more: [2.5.0](https://github.com/mitsuhiko/minijinja/releases/tag/2.5.0) and
    [2.4.0](https://github.com/mitsuhiko/minijinja/releases/tag/2.5.0)

### Testing

- cli: Disable e2e tests for ARM

## [v2.8.0](https://github.com/rash-sh/rash/tree/v2.8.0) - 2024-11-07

### Added

- cli: Add `script` argument for inline script
- deps: Enable `loop_controls` feature in minijinja

### Build

- deps: Update Rust crate serde-error to v0.1.3
- deps: Update Rust crate serde to v1.0.214

## [v2.7.6](https://github.com/rash-sh/rash/tree/v2.7.6) - 2024-10-24

### Fixed

- book: Change static to const
- ci: Clippy Github Action name typo
- task: Delete `special.rs` file not in use
- Formatting issues

### Build

- deps: Update Rust crate proc-macro2 to v1.0.87
- deps: Update Rust crate clap to v4.5.20
- deps: Update Rust crate proc-macro2 to v1.0.88
- deps: Update Rust crate ipc-channel to 0.19
- deps: Update Rust crate serde_json to v1.0.129
- deps: Update Rust crate serde_json to v1.0.130
- deps: Update Rust crate serde_json to v1.0.131
- deps: Update Rust crate serde_json to v1.0.132
- deps: Update Rust crate syn to v2.0.80
- deps: Update Rust crate syn to v2.0.81
- deps: Update Rust crate syn to v2.0.82
- deps: Update rust Docker tag to v1.82.0
- deps: Update Rust crate serde to v1.0.211
- deps: Update Rust crate proc-macro2 to v1.0.89
- deps: Update Rust crate serde to v1.0.212
- deps: Update Rust crate serde to v1.0.213
- deps: Update Rust crate syn to v2.0.83
- deps: Update Rust crate syn to v2.0.84
- deps: Update Rust crate syn to v2.0.85
- deps: Update Rust crate regex to v1.11.1
- deps: Update Rust crate fern to 0.7.0

### Refactor

- core: Remove String from function arg
- Refactored get_module_name method

## [v2.7.5](https://github.com/rash-sh/rash/tree/v2.7.5) - 2024-10-06

### Build

- Add jemalloc for musl

## [v2.7.4](https://github.com/rash-sh/rash/tree/v2.7.4) - 2024-10-06

### Documentation

- vars: Fix debug function call

### Build

- deps: Update Rust crate clap to v4.5.18
- deps: Update Rust crate syn to v2.0.79
- deps: Update Rust crate tempfile to v3.13.0
- deps: Update Rust crate regex to v1.11.0
- deps: Update Rust crate clap to v4.5.19
- deps: Update Rust crate serde_with to v3.10.0
- deps: Update Rust crate serde_with to v3.11.0
- deps: Update Rust crate ipc-channel to v0.18.3
- Optimize release binary

## [v2.7.3](https://github.com/rash-sh/rash/tree/v2.7.3) - 2024-09-18

### Added

- ci: Add release.sh script

### Fixed

- vars: Make `rash.path` canonical for coherence with `rash.dir`

### Build

- deps: Update Rust crate **minijinja** to v2.3.1
- deps: Update Rust crate clap to v4.5.17
- deps: Update Rust crate serde_json to v1.0.128
- deps: Update Rust crate serde to v1.0.210
- deps: Update rust to v1.81
- deps: Update Rust crate syn to v2.0.77
- deps: Update Rust crate ignore to v0.4.23
- deps: Remove pinned versions from `Cargo.toml`
- docker: Update target base image version to trixie-20240904-slim
- Remove death code

### Testing

- module: Add e2e for include

## [v2.7.2](https://github.com/rash-sh/rash/tree/v2.7.2) - 2024-09-16

### Fixed

- task: Add serde to handle result from fork in become tasks

### Documentation

- lookup: Add example and comments to passwordstore examples
- Add to changelog missing info for v2.7.1

### Refactor

- vars: Simplify the builtin vars implementation

## [v2.7.1](https://github.com/rash-sh/rash/tree/v2.7.1) - 2024-09-15

### Fixed

- core: Add script path to task name output
- module: Include continue workflow in the previous context

## [v2.7.0](https://github.com/rash-sh/rash/tree/v2.7.0) - 2024-09-15

### Added

- lookup: Add `subkey` option to passwordstore

### Build

- deps: Change clippy to clechasseur/rs-clippy-check action to v3

## [v2.6.0](https://github.com/rash-sh/rash/tree/v2.6.0) - 2024-09-15

### Added

- module: Add include

### Documentation

- Update dotfiles example refactorized

## [v2.5.0](https://github.com/rash-sh/rash/tree/v2.5.0) - 2024-09-10

### Added

- lookup: Add `returnall` option to passwordstore

## [v2.4.0](https://github.com/rash-sh/rash/tree/v2.4.0) - 2024-09-10

### Added

- module: Make `render_params` force string optional

### Fixed

- ci: Remove `fetch-depth: 0` to get just last commit on commitlint
- ci: Add permissions to commitlint action

### Documentation

- lookup: Remove TODO as completed
- Add find lookup example and update dots script
- Update dots example

### Build

- deps: Update Rust crate syn to v2.0.75
- deps: Update wagoid/commitlint-github-action action to v6.1.0
- deps: Update wagoid/commitlint-github-action action to v6.1.1
- deps: Update KSXGitHub/github-actions-deploy-aur action to v3
- deps: Update Rust crate quote to v1.0.37
- deps: Update Rust crate serde_json to v1.0.127
- deps: Update Rust crate serde to v1.0.209
- deps: Update Rust crate syn to v2.0.76
- deps: Update Rust crate minijinja to v2.2.0
- deps: Update KSXGitHub/github-actions-deploy-aur action to v3.0.1
- deps: Update wagoid/commitlint-github-action action to v6.1.2
- deps: Update rust Docker tag to v1.81.0

### Refactor

- core: Merge `minijinja::Value` instead of using json
- core: Replace minijinja value by serde_json in docopt
- core: Improbe `merge_json` performance
- core: Small tweak in parse function in docopt
- jinja: Expose render with `force_string` functions
- jinja: Improve `Value` transformations
- lookup: Direct serde between `Params` and `minijinja::Value`

### Testing

- module: Add `set_vars.rh` to examples

## [v2.3.1](https://github.com/rash-sh/rash/tree/v2.3.1) - 2024-08-15

### Fixed

- task: Render iterator when item used in vars

### Documentation

- Order changelog groups

## [v2.3.0](https://github.com/rash-sh/rash/tree/v2.3.0) - 2024-08-15

### Added

- lookup: Add find reusing module logic

### Build

- deps: Update Rust crate serde_json to v1.0.125
- deps: Update Rust crate serde to v1.0.208

### Fixed

- task: Support `omit` in `vars`
- task: Render params recursivey and respect omit
- task: Use vars to render iterator loop

## [v2.2.0](https://github.com/rash-sh/rash/tree/v2.2.0) - 2024-08-14

### Build

- deps: Update Rust crate serde to v1.0.207

### Fixed

- jinja: Omit not trigger error when default variable exists
  - **BREAKING**: use `default(omit)` instead of `default(omit())`.

## [v2.1.1](https://github.com/rash-sh/rash/tree/v2.1.1) - 2024-08-11

### Build

- deps: Update Rust crate serde_json to v1.0.123

### Fixed

- task: Render vars recursively

## [v2.1.0](https://github.com/rash-sh/rash/tree/v2.1.0) - 2024-08-11

### Added

- jinja: Enable `tojson` filter from minijinja
- lookup: Add passwordstore

### Build

- deps: Update Rust crate clap to v4.5.15
- deps: Update Rust crate syn to v2.0.73
- deps: Update Rust crate serde to v1.0.206
- deps: Update Rust crate syn to v2.0.74

### Documentation

- jinja: Add lookups programmatically to Rash book
- jinja: Add section with lookups and filters
- Replace Tera doc with MiniJinja
- Add debug vars and context info
- Fix index

### Fixed

- module: `set_vars` overwrites previous variables

### Refactor

- jinja: Add macro for generating add lookup function
- module: Move module::utils to utils
- task: Change `test_render_params_with_vars_array_concat`
- Create jinja module

### Testing

- task: Add vars concat arrays test

## [v2.0.1](https://github.com/rash-sh/rash/tree/v2.0.1) - 2024-08-09

### Build

- Remove armhf build

### Documentation

- Update examples with MiniJinja breacking changes

### Fixed

- Minor docs and refactors

### Refactor

- Use minijinja::Value instead of Vars abstraction

### Testing

- task: Check item is removed from vars after execute loop task

## [v2.0.0](https://github.com/rash-sh/rash/tree/v2.0.0) - 2024-08-09

### **BREAKING**

Replaced Tera with Minijinja, enhancing the project's versatility and bringing near-complete
compatibility with Jinja2 syntax. This upgrade resolves several critical issues, including improved
handling of `()` in expressions.

With Minijinja, Rash now overcomes the limitations previously imposed by the Jinja2 engine.

### Build

- deps: Update Rust crate serde to v1.0.204
- deps: Update Rust crate syn to v2.0.69
- deps: Update Rust crate syn to v2.0.70
- deps: Update Rust crate clap to v4.5.9
- deps: Update Rust crate syn to v2.0.71
- deps: Update Rust crate syn to v2.0.72
- deps: Update Rust crate clap to v4.5.10
- deps: Update Rust crate similar to v2.6.0
- deps: Update Rust crate serde_with to v3.9.0
- deps: Update Rust crate env_logger to v0.11.4
- deps: Update Rust crate clap to v4.5.11
- deps: Update Rust crate serde_json to v1.0.121
- deps: Update Rust crate clap to v4.5.12
- deps: Update Rust crate clap to v4.5.13
- deps: Update Rust crate serde_json to v1.0.122
- deps: Update Rust crate regex to v1.10.6
- deps: Update wagoid/commitlint-github-action action to v6.0.2
- deps: Update Rust crate tempfile to v3.12.0
- deps: Update Rust crate serde to v1.0.205
- deps: Update Rust crate clap to v4.5.14
- deps: Update rust Docker tag to v1.80.1

### Documentation

- Change from list to script in release workflow

### Refactor

- tera: Change Jinja2 engine for minijinja
- Replace lazy_static with std from 1.80

## [v1.10.5](https://github.com/rash-sh/rash/tree/v1.10.5) - 2024-07-04

### Fixed

- module: Not display for Content::Bytes in Copy

### Refactor

- module: Improve readalability in Copy

## [v1.10.4](https://github.com/rash-sh/rash/tree/v1.10.4) - 2024-07-04

### Build

- deps: Update Rust crate serde_json to v1.0.118
- deps: Update Rust crate log to v0.4.22
- deps: Update Rust crate clap to v4.5.8
- deps: Update Rust crate serde_json to v1.0.119
- deps: Update Rust crate serde_with to v3.8.2
- deps: Update Rust crate serde_json to v1.0.120
- deps: Update KSXGitHub/github-actions-deploy-aur action to v2.7.2
- deps: Update Rust crate serde_with to v3.8.3

### Fixed

- module: Copy binary data

## [v1.10.3](https://github.com/rash-sh/rash/tree/v1.10.3) - 2024-06-24

### Build

- deps: Update Rust crate lazy_static to v1.5.0
- deps: Update Rust crate syn to v2.0.68
- deps: Update Rust crate strum to v0.26.3
- Fix AUR gpg key fingerprint

## [v1.10.2](https://github.com/rash-sh/rash/tree/v1.10.2) - 2024-06-21

### Added

- ci: Add automerge in patch versions for renovate
- ci: Add autotag workflow

### Build

- deps: Update Rust crate nix to 0.28
- deps: Update softprops/action-gh-release action to v2
- deps: Update mindsers/changelog-reader-action action to v2.2.3
- deps: Bump mio from 0.8.10 to 0.8.11
- deps: Update Rust crate serde_with to 3.7
- deps: Update wagoid/commitlint-github-action action to v6
- deps: Update Rust crate similar to 2.5
- deps: Update rust Docker tag to v1.77.0
- deps: Update rust Docker tag to v1.77.1
- deps: Update KSXGitHub/github-actions-deploy-aur action to v2.7.1
- deps: Update wagoid/commitlint-github-action action to v6.0.1
- deps: Update Rust crate serde_with to 3.8
- deps: Update Rust crate clap to 4.5.4
- deps: Update Rust crate criterion to 0.5.1
- deps: Update rust Docker tag to v1.77.2
- deps: Update Rust crate byte-unit to 5.1.4
- deps: Update Rust crate cargo-husky to 1.5.0
- deps: Update Rust crate chrono to 0.4.38
- deps: Update Rust crate fern to 0.6.2
- deps: Update Rust crate env_logger to 0.11.3
- deps: Update Rust crate ignore to 0.4.22
- deps: Update Rust crate itertools to 0.12.1
- deps: Update Rust crate log to 0.4.21
- deps: Update Rust crate proc-macro2 to 1.0.81
- deps: Update Rust crate regex to 1.10.4
- deps: Update Rust crate semver to 1.0.22
- deps: Update Rust crate serde to 1.0.200
- deps: Update Rust crate serde_with to 3.8.1
- deps: Update Rust crate serde_json to 1.0.116
- deps: Update Rust crate strum to 0.26.2
- deps: Update Rust crate quote to 1.0.36
- deps: Update Rust crate schemars to 0.8.17
- deps: Update Rust crate serde-error to 0.1.2
- deps: Update Rust crate tempfile to 3.10.1
- deps: Update rust Docker tag to v1.78.0
- deps: Update Rust crate strum_macros to 0.26.2
- deps: Update Rust crate tera to 1.19.1
- deps: Update Rust crate syn to 2.0.60
- deps: Update Rust crate serde_yaml to v0.9.34
- deps: Update Rust crate schemars to v0.8.18
- deps: Update Rust crate semver to v1.0.23
- deps: Update Rust crate proc-macro2 to v1.0.82
- deps: Update Rust crate serde to v1.0.201
- deps: Update Rust crate serde_json to v1.0.117
- deps: Update Rust crate syn to v2.0.62
- deps: Update Rust crate syn to v2.0.63
- deps: Update Rust crate serde to v1.0.202
- deps: Update Rust crate schemars to v0.8.19
- deps: Update peaceiris/actions-gh-pages action to v4
- deps: Update Rust crate mdbook to v0.4.38
- deps: Update Rust crate syn to v2.0.64
- deps: Update Rust crate itertools to 0.13.0
- deps: Update Rust crate mdbook to v0.4.40
- deps: Update Rust crate proc-macro2 to v1.0.83
- deps: Update Rust crate syn to v2.0.65
- deps: Update Rust crate schemars to v0.8.20
- deps: Update Rust crate schemars to v0.8.21
- deps: Update Rust crate syn to v2.0.66
- deps: Update Rust crate nix to 0.29
- deps: Update Rust crate proc-macro2 to v1.0.84
- deps: Update Rust crate serde to v1.0.203
- deps: Update Rust crate ipc-channel to v0.18.1
- deps: Update Rust crate proc-macro2 to v1.0.85
- deps: Update Rust crate strum_macros to v0.26.3
- deps: Update Rust crate clap to v4.5.6
- deps: Update Rust crate strum_macros to v0.26.4
- deps: Update Rust crate regex to v1.10.5
- deps: Update Rust crate clap to v4.5.7
- deps: Update Rust crate syn to v2.0.67
- deps: Update Rust crate proc-macro2 to v1.0.86
- deps: Update rust Docker tag to v1.79.0
- deps: Update Rust crate tera to v1.20.0

### Fixed

- ci: Automerge all patches
- Cargo clippy warnings

## [v1.10.1](https://github.com/rash-sh/rash/tree/v1.10.1) - 2024-02-23

### Added

- ci: Add renovate
- module: Add pacman
- module: Check pacman upgrades before execution

### Build

- book: Update mdbook to 0.4.34
- deps: Bump rustix from 0.37.23 to 0.37.25
- deps: Bump unsafe-libyaml from 0.2.9 to 0.2.10
- deps: Bump shlex from 1.2.0 to 1.3.0
- deps: Update Rust crate mdbook to 0.4.37
- deps: Update KSXGitHub/github-actions-deploy-aur action to v2.7.0
- deps: Update Rust crate term_size to 1.0.0-beta1
- deps: Update Rust crate itertools to 0.12
- deps: Update Rust crate regex to 1.10
- deps: Update Rust crate serde_with to 3.6
- deps: Update Rust crate strum to 0.26
- deps: Update Rust crate console to 0.15.8
- deps: Update Rust crate term_size to 1.0.0-beta.2
- deps: Update wagoid/commitlint-github-action action to v5
- deps: Update docker/setup-qemu-action action to v3
- deps: Update docker/setup-buildx-action action to v3
- deps: Update actions/checkout action to v4
- deps: Update rust Docker tag to v1.76.0
- deps: Update mindsers/changelog-reader-action action to v2.2.2
- deps: Update Rust crate env_logger to 0.11
- deps: Update Rust crate ipc-channel to 0.18
- deps: Update Rust crate similar to 2.4
- deps: Update Rust crate strum_macros to 0.26
- deps: Update Rust crate clap to 4.5
- deps: Update Rust crate byte-unit to v5
- deps: Update lock file
- docker: Update debian to latest bookworm version
- Compress binary with upx
- Fix macOS and push images
- Increase min rust version to 1.74

### Documentation

- ci: Remove patch versions from web page
- core: Add comment about tera bug
- module: Include pacman examples and remove new lines in params
- vars: Add debug command to show all vars in current context

### Fixed

- ci: Fix strip ref prefix from version in github pages action
- core: Log errors instead of trace
- core: Enable vars in when param
- core: Add log trace for extend vars
- core: Allow module log for empty output
- core: Log with colors just if terminal
- docker: Update to rust 1.72.0
- docker: Update to rust 1.75.0

### Refactor

- core: Replace match with and_then for readibility
- module: Add run_test function for pacman integration tests
- Replace to_string to to_owner when possible
- Remove match in favor of map if possible
- Remove some match statements

### Testing

- Add docopt benches

## [v1.10.0](https://github.com/rash-sh/rash/tree/v1.10.0) - 2023-09-12

### Added

- core: Add output option to print log raw mode

### Fixed

- ci: Run jobs just in PR or master branch
- deps: Remove users crate dependency

## [v1.9.0](https://github.com/rash-sh/rash/tree/v1.9.0) - 2023-09-07

### Added

- task: Add `vars` optional field

### Build

- Upgrade to Rust 1.70 and fix new clippy warnings
- Update compatible versions
- Upgrade incompatible versions
- Add memfd feature to ipc-channel
- Disable memfd for ipc-channel
- Set resolver = "2"

### Documentation

- Add dotfile description
- Fix readme typo

### Fixed

- ci: Update workers to latest versions
- ci: Upgrade cache action version to v2
- ci: Update to node16 github actions
- ci: Replace `actions-rs/toolchain` with `dtolnay/rust-toolchain`
- ci: Change dtolnay/rust-toolchaint to stable
- ci: Remove container and downgrade to ubuntu 20
- core: Improve docopt performance prefiltering possible options
- core: Handle docopt edge cases with optiona arguments
- task: Improve error message when become fails
- Cargo clippy errors

### Removed

- Command module: `transfer_pid_1` (use `transfer_pid` instead)

## [v1.8.6](https://github.com/rash-sh/rash/tree/v1.8.6) - 2023-01-27

### Added

- module: Support `chdir` in command module

### Build

- book: Update mdbook to 0.4.25
- deps: Bump prettytable-rs from 0.8.0 to 0.10.0
- Upgrade to Rust 1.67 and fix new clippy warnings

### Fixed

- ci: Remove build scope from commitlintrc
- core: Set up to current dir parent path when empty
- module: Add trace for command exec

## [v1.8.5](https://github.com/rash-sh/rash/tree/v1.8.5) - 2022-12-20

### Added

- Add `git-cliff` to update CHANGELOG automatically

### Build

- Upgrade to Rust 1.66 and fix new clippy warnings
- Add arm64 docker images

### Documentation

- Fix build status badget

### Fixed

- ci: Add local versions in dependencies
- cli: Change skipping log to debug

### Refactor

- module: Implement trait Module

## [v1.8.4](https://github.com/rash-sh/rash/tree/v1.8.4) (2022-10-24)

### Fixed

- ci: Read version from `Cargo.toml`

## [v1.8.3](https://github.com/rash-sh/rash/tree/v1.8.3) (2022-10-24) [YANKED]

### Fixed

- cli: Support repeated arguments in docopt (#281)
- cli: Help not ignored when positional required in docopt (#283)
- cli: Improve tera error handling and add a trace all verbose option (#287)
- docs: Add default values and fix examples (#285)

## [v1.8.2](https://github.com/rash-sh/rash/tree/v1.8.2) (2022-08-15)

### Fixed

- Fix multi-word variable repr for options when true in docopt (#274)

## [v1.8.1](https://github.com/rash-sh/rash/tree/v1.8.1) (2022-08-15)

### Fixed

- Fix multi-word variable repr for options in docopt (#273)

## [v1.8.0](https://github.com/rash-sh/rash/tree/v1.8.0) (2022-06-30)

### Added

- Support all data structures in loops (#263)

## [v1.7.1](https://github.com/rash-sh/rash/tree/v1.7.1) (2022-06-13)

### Fixed

- Update Debian image to bullseye and Rust to 1.61.0
- Bumps [regex](https://github.com/rust-lang/regex) from 1.5.4 to 1.5.5.
  - [Release notes](https://github.com/rust-lang/regex/releases)
  - [Changelog](https://github.com/rust-lang/regex/blob/master/CHANGELOG.md)
  - [Commits](https://github.com/rust-lang/regex/compare/1.5.4...1.5.5)
- Update ipc-channel to 0.16 and run `cargo update`

## [v1.7.0](https://github.com/rash-sh/rash/tree/v1.7.0) (2022-01-26)

### Added

- Rename `transfer_pid_1` to `transfer_pid` in command module
- Add module debug (#241)

## [v1.6.1](https://github.com/rash-sh/rash/tree/v1.6.1) (2022-01-22)

### Fixed

- Options variables are now accessible (#236)
- Update to Rust 1.58.1

## [v1.6.0](https://github.com/rash-sh/rash/tree/v1.6.0) (2022-01-20)

### Added

- Add parse options to docopt implementation (#232)
- Use `cross` for musl docker image (#232)

## [v1.5.0](https://github.com/rash-sh/rash/tree/v1.5.0) (2022-01-09)

### Added

- Add become (#220)
- Add `omit()` for omitting parameters programmatically (#70)
- Add preserve mode to copy module (#214)
- Add docopt to `rash` files (#212)

### Fixed

- Format mode in diff as octal in File module

## [v1.4.1](https://github.com/rash-sh/rash/tree/v1.4.1) (2021-12-24)

### Fixed

- Fix log with print in normal diff

## [v1.4.0](https://github.com/rash-sh/rash/tree/v1.4.0) (2021-12-22)

### Added

- Add find module

### Fixed

- Fix `rash.dir` as absolute according with docs
- Fix publish packages to crates.io

## [v1.3.1](https://github.com/rash-sh/rash/tree/v1.3.1) (2021-12-19)

### Added

- Automatically added body to GitHub release

### Fixed

- Update rash package versions in Cargo.lock (missing in 1.3.0)

## [v1.3.0](https://github.com/rash-sh/rash/tree/v1.3.0) (2021-12-19)

### Added

- Add `changed_when` optional field in task
- Add support for arrays in `when` and `changed_when`
- Add clearer logger for diff files
- Add src option to copy module
- Add `check` mode

### Fixed

- Parsed `when` and `changed_when` when they are booleans
- Builtin dir when current dir returns `.`
- Check `when` for each different item in loop
- Remove vendor on release

## [v1.2.0](https://github.com/rash-sh/rash/tree/v1.2.0) (2021-12-17)

### Added

- Add diff param and apply in file, copy and template modules (#190)
- Get params doc from struct (#189)

### Fixed

- Add warn and error to stderr instead of stdout
- Remove `--all-features` from release

## [v1.1.0](https://github.com/rash-sh/rash/tree/v1.1.0) (2021-12-12)

### Added

- Add file module (#180)

## [v1.0.2](https://github.com/rash-sh/rash/tree/v1.0.2) (2021-12-07)

### Added

- Add AUR packages automatic build and publish
- Release with signed tags
- Add releases binaries with Linux Glib >= 2.17 support and macOS

## [v1.0.1](https://github.com/rash-sh/rash/tree/v1.0.1) (2021-12-03)

### Bug fixes

- Remove duplicate error messages

## [v1.0.0](https://github.com/rash-sh/rash/tree/v1.0.0) (2020-06-11)

First stable version released:

### modules

- assert
- command
- copy
- template
- set_vars

### tasks

- when
- register
- ignore_errors
- loop

### vars

- rash
  - args
  - dir
  - path
  - user.uid
  - user.gid
- env

## v0.1.0

Core version released:

- data structure
- error management
- log
- execution
- cli

### modules

- add command (basic functionality)
