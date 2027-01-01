# Compilar e revisar o Blood Launcher

O projeto tem como alvo o Android ARM64 e o Windows x64. A única versão de Minecraft Java Edition prevista é a 26.3. Os arquivos da Mojang e os recursos preparados ficam fora do Git e dos pacotes distribuídos.

## Android ARM64

Em [Actions → android](https://github.com/alencarppl07-pixel/BLOOD-MINECRAFT-LAUNCHER/actions/workflows/android.yml), use **Run workflow** na branch `starling` com os valores padrão. O [fluxo da base](../.github/workflows/android.yml) também compila outras arquiteturas. No resumo da execução, confira o trabalho `apk (arm64-v8a, aarch64-linux-android)` e procure o artefato `starling-apk-arm64-v8a`. A assinatura de teste pode mudar a cada compilação.

Para conferir o APK extraído sem instalá-lo, use o Android SDK Build Tools 35.0.0 no PATH. No PowerShell, substitua o nome pelo caminho do arquivo.

```powershell
apksigner verify --verbose .\arquivo.apk
aapt2 dump badging .\arquivo.apk | Select-String 'package:|native-code:'
Get-FileHash .\arquivo.apk -Algorithm SHA256
```

O pacote de referência usa `io.github.juanluci.starling.preview`. A arquitetura deve ser `arm64-v8a`. Não use o login nem os serviços de atualização do projeto original com essa compilação. Os identificadores próprios e a verificação de posse do Blood ainda serão implementados.

Para compilar localmente, instale a versão de Rust de [tools/ci/rust-version](../tools/ci/rust-version), `rust-src`, o alvo `aarch64-linux-android`, cargo-ndk 3.5.4, JDK 25, Python 3.10+, plataforma 36, Build Tools 35.0.0 e NDK 28.2.13676358. Configure `ANDROID_HOME`. O [script de empacotamento](../packaging/android/build_apk.py) usa dependências verificadas em cache local para compilar os exportadores. Mantenha o cache fora do controle de versão.

```sh
python3 packaging/android/build_apk.py --abi arm64-v8a --profile quick --preview
```

O fluxo ARM64 de referência prepara também as bibliotecas dinâmicas e o código instrumentado para mods. Use o fluxo completo para reproduzir o artefato de CI.

## Windows x64

Em [Actions → Windows x64](https://github.com/alencarppl07-pixel/BLOOD-MINECRAFT-LAUNCHER/actions/workflows/windows-x64.yml), use **Run workflow** na branch `starling`. O [fluxo](../.github/workflows/windows-x64.yml) verifica o cabeçalho PE dos dois executáveis, chama a ajuda em diretórios temporários e reúne os binários, avisos e checksums em `windows-x64-baseline`. Isso testa a inicialização pela linha de comando. O launcher gráfico de Windows será desenvolvido separadamente.

Para repetir a compilação em PowerShell, use Rustup e as ferramentas de C++ e SDK do Windows do Visual Studio. Execute na raiz do projeto.

```powershell
$rust = (Get-Content -Raw tools/ci/rust-version).Trim() + '-x86_64-pc-windows-msvc'
rustup toolchain install $rust --profile minimal
cargo "+$rust" build --locked --profile quick -p sunrise-game --bin sunrise-client -p sunrise-prepare --bin sunrise-prepare
.\target\quick\sunrise-client.exe --help
.\target\quick\sunrise-prepare.exe --help
```

## Trazer atualizações sem substituir o trabalho do fork

O [commit inicial](https://github.com/alencarppl07-pixel/BLOOD-MINECRAFT-LAUNCHER/commit/32ac7308de7c979f38e9e4699b622e1d3ef6f4c0) preserva a árvore do [Starling original](https://github.com/starling-client/starling/commit/f1a187f08476fd77fd866b426e273d811cc119e7) em um histórico independente. Em um novo clone, adicione o remoto uma vez com `git remote add upstream https://github.com/starling-client/starling.git`.

1. Comece com o diretório limpo. Em uma branch de revisão, compare o último commit integrado com o candidato. Na próxima revisão, substitua o SHA inicial pelo último que tiver sido incorporado.
   ```sh
   git fetch origin starling
   git fetch upstream starling
   git switch -c sync/revisao origin/starling
   anterior=f1a187f08476fd77fd866b426e273d811cc119e7
   git diff --stat "$anterior" upstream/starling
   git diff "$anterior" upstream/starling -- LICENSE LICENSES/ THIRD_PARTY_NOTICES.md research-lock.json .github/workflows/
   ```
2. Revise as mudanças compatíveis antes de aplicar commits específicos com `git cherry-pick -x <sha>`. Preserve identidade, serviços e chaves próprios, versão, licenças e avisos. Registre o que entrou e o que ficou pendente.
3. Consulte o [Horizon de PC](https://github.com/horizon-rust/horizon) como referência. O código novo usa [LGPL](https://github.com/horizon-rust/horizon/blob/main/LICENSE) e o projeto segue outra versão do jogo. Prefira as correções já incorporadas pela base Android. Para contribuições antigas sob MIT, verifique o commit e as licenças de cada arquivo. Evite fusões automáticas entre esses projetos.
4. Rode `python3 tools/check_public_tree.py` e `python3 tools/ci/check_repository_hygiene.py`. Confira os dois fluxos de compilação, repita os testes em dispositivos isolados e valide os mods nativos para o commit, perfil e arquitetura exatos. Nunca envie a pasta `.local/`, JARs, recursos preparados ou chaves de assinatura.
