# ARA 1303 · Explorador de História Local

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="190" alt="ARA 1303 logo">

> Descubra conexões e curiosidades escondidas na história local.

Parte da família ARA (13xx · Cultura, Memória & Futuro). ARA 1303 · Explorador de História Local — descobre conexões e curiosidades de história local (família ARA 13xx)

## O que faz

Monta um grafo de pessoas, lugares, eventos e temas e encontra nós centrais, componentes conectados, curiosidades isoladas, triângulos, pontes entre tipos e o caminho mais curto entre duas entidades — para os elos surpreendentes aparecerem primeiro.

A interface (escura, única deste agente):

![print](assets/print.png)

## Demo (offline, fictícia, determinística)

```console
$ ./bin/ara1303 demo
{
  "name": "Vila Aurora network (fictional)",
  "entities": 11,
  "connections": 12,
  "kinds": 5,
  "hubs": [
    "market",
    "mill"
  ],
  "isolated": [
    "lighthouse"
  ],
  "components": [
    [
      "ana",
      "chapel",
      "flood",
      "library",
      "market",
      "mill",
      "railway",
      "river",
      "teacher",
      "union"
    ],
    [
      "lighthouse"
    ]
  ],
  "componentCount": 2,
  "triangles": 2,
  "crossKindEdges": 9,
  "ranked": [
    {
      "id": "market",
      "label": "Market Square",
      "kind": "place",
      "year": 1910,
      "degree": 5
    },
    {
      "id": "mill",
      "label": "Old Mill",
      "kind": "place",
      "year": 1892,
      "degree": 5
    },
    {
      "id": "ana",
      "label": "Ana the Baker",
      "kind": "person",
      "year": 1905,
      "degree": 2
    },
    {
      "id": "flood",
      "label": "Flood of 1912",
      "kind": "event",
      "year": 1912,
      "degree": 2
    },
    {
      "id": "library",
      "label": "Town Library",
      "kind": "place",
      "year": 1962,
      "degree": 2
    },
    {
      "id": "railway",
      "label": "Rail Station",
      "kind": "place",
      "year": 1927,
      "degree": 2
    },
    {
      "id": "river",
      "label": "River Trade",
      "kind": "theme",
      "year": 1748,
      "degree": 2
    },
    {
      "id": "union",
      "label": "Railway Union",
      "kind": "group",
      "year": 1933,
      "degree": 2
    },
    {
      "id": "chapel",
      "label": "Riverside Chapel",
      "kind": "place",
      "year": 1748,
      "degree": 1
    },
    {
      "id": "teacher",
      "label": "Teacher Marta",
      "kind": "person",
      "year": 1940,
      "degree": 1
    },
    {
      "id": "lighthouse",
      "label": "Abandoned Lighthouse",
      "kind": "place",
      "year": 1880,
      "degree": 0
    }
  ],
  "pathFrom": "ana",
  "pathTo": "railway",
  "shortestPath": [
    "ana",
    "market",
    "railway"
  ],
  "curiosities": [
    "biggest hub: Market Square (5 connections)",
    "isolated curiosity: Abandoned Lighthouse (place)",
    "oldest entity: River Trade (1748)",
    "2 separate story islands"
  ]
}
```

Gráfico gerado pela própria ferramenta (comando `grafico`, determinístico byte a byte):

![grafico](assets/grafico.svg)

## Como rodar

Só precisa da toolchain padrão listada no Makefile. Depois:

```console
make check
./bin/ara1303 demo
./bin/ara1303 explore exemplo/rede.json
./bin/ara1303 serve   # http://127.0.0.1:13030
```

Rust stable (cargo), zero external crates.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | Saúde do serviço → `{"ok":true,"agente":"ara1303","porta":13030}` |
| `GET /api/demo` | Entrada + resultado da demo |
| `POST /api/explore` | Executa a análise principal no seu JSON |

## Testes

```console
cargo test
```

Cobre o núcleo, a página trilíngue (mesmas chaves i18n em EN/PT/ES, seletor, preferência salva, inglês padrão) e estes três READMEs.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:13030`, usa só a biblioteca padrão (zero dependências), sem conta, sem telemetria, sem rede externa, sem CDN. Seus dados nunca saem desta máquina.

## Limites honestos

Limites honestos: uma conexão no grafo é só uma afirmação que você registrou — não prova uma relação histórica. Trate as curiosidades como pistas de pesquisa e confira em fontes primárias. A rede da demo é fictícia.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
