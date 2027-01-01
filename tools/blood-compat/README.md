# Sondagem da Launch API 26.4.1 no Windows x64

Experimento isolado para o Blood Launcher. O utilitário em Rust lê os dois documentos JSON de `--launch-api` e confere a versão, as opções necessárias, o canal de sessão pela entrada padrão e o Java 25. Não carrega contas, arquivos de Minecraft, mods ou mundos. Um resultado positivo demonstra apenas compatibilidade com as opções verificadas.

O [teste no Windows](../../.github/workflows/compat-26-4-1.yml) usa o pacote x64 do Horizon de 30/12/2026, em uma pasta temporária, com SHA-256 fixado após verificação da assinatura dos checksums. O pacote tem prazo de retenção no projeto de origem. Se expirar, é preciso verificar uma nova versão assinada antes de atualizar o teste. Os executáveis externos não são publicados como artefato nem incluídos no repositório.

- [Contrato de lançamento de outro launcher](https://github.com/horizon-rust/horizon/blob/66610a21ef0f07dd79a9c333f58d96a10c3b4186/docs/api/launch.md)
- [Guia de integração e requisitos de posse](https://github.com/horizon-rust/horizon/blob/66610a21ef0f07dd79a9c333f58d96a10c3b4186/docs/api/launch-guide.md)

Para testar o validador localmente, execute `cargo test --locked` nesta pasta. Com os dois documentos JSON, execute `cargo run --locked -- client.json prepare.json`. Os documentos nunca devem conter uma sessão real.
