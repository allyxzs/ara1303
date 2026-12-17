# ARA 1303 · Explorador de Historia Local

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="190" alt="ARA 1303 logo">

> Descubre conexiones y curiosidades escondidas en la historia local.

Parte de la familia ARA (13xx · Cultura, Memoria y Futuro). ARA 1303 · Explorador de História Local — descobre conexões e curiosidades de história local (família ARA 13xx)

## Qué hace

Construye un grafo de personas, lugares, eventos y temas y encuentra nodos centrales, componentes conectados, curiosidades aisladas, triángulos, puentes entre tipos y el camino más corto entre dos entidades — para que los enlaces sorprendentes aparezcan primero.

La interfaz (oscura, única de este agente):

![print](assets/print.png)

## Demo (sin conexión, ficticia, determinista)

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

Gráfico generado por la propia herramienta (comando `grafico`, determinista byte a byte):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

Solo necesita la toolchain estándar indicada en el Makefile. Después:

```console
make check
./bin/ara1303 demo
./bin/ara1303 explore exemplo/rede.json
./bin/ara1303 serve   # http://127.0.0.1:13030
```

Rust stable (cargo), zero external crates.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | Salud del servicio → `{"ok":true,"agente":"ara1303","porta":13030}` |
| `GET /api/demo` | Entrada + resultado de la demo |
| `POST /api/explore` | Ejecuta el análisis principal con tu JSON |

## Pruebas

```console
cargo test
```

Cubre el núcleo, la página trilingüe (mismas claves i18n en EN/PT/ES, selector, preferencia guardada, inglés por defecto) y estos tres README.

## Privacidad

Local y privado por diseño: el servidor escucha solo en `127.0.0.1:13030`, usa solo la biblioteca estándar (cero dependencias), sin cuenta, sin telemetría, sin red externa, sin CDN. Tus datos nunca salen de esta máquina.

## Límites honestos

Límites honestos: una conexión en el grafo es solo una afirmación que registraste — no prueba una relación histórica. Trata las curiosidades como pistas de investigación y verifícalas en fuentes primarias. La red de la demo es ficticia.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
