{
  "format": "ohmypipeline",
  "version": 2,
  "nodes": [
    {
      "id": "n1",
      "type": "read_csv",
      "label": "taxi_1m.csv",
      "position": [
        0,
        592
      ],
      "params": {
        "path": "../.data/nyc/taxi_1m.csv"
      }
    },
    {
      "id": "n2",
      "type": "query",
      "label": "Paid trips",
      "position": [
        300,
        704
      ],
      "params": {
        "expr": "fare_amount > 0 and trip_distance > 0"
      }
    },
    {
      "id": "n3",
      "type": "assign",
      "label": "Tip %",
      "position": [
        600,
        800
      ],
      "params": {
        "expr": "tip_amount / fare_amount * 100",
        "name": "tip_pct"
      }
    },
    {
      "id": "n4",
      "type": "groupby",
      "label": "By payment",
      "position": [
        1040,
        560
      ],
      "params": {
        "aggs": "fare_amount:mean, tip_pct:mean, trip_distance:count",
        "by": "payment_type"
      }
    },
    {
      "id": "n5",
      "type": "sort_values",
      "label": "Most trips",
      "position": [
        1480,
        720
      ],
      "params": {
        "ascending": false,
        "by": "trip_distance count"
      }
    },
    {
      "id": "n6",
      "type": "chart",
      "label": "Fare by payment",
      "position": [
        1780,
        560
      ],
      "params": {
        "mark": "bar",
        "series": "",
        "x": "payment_type",
        "y": "fare_amount mean"
      }
    },
    {
      "id": "n7",
      "type": "dt",
      "label": "Pickup hour",
      "position": [
        300,
        816
      ],
      "params": {
        "accessor": "hour",
        "column": "tpep_pickup_datetime"
      }
    },
    {
      "id": "n8",
      "type": "groupby",
      "label": "Trips by hour",
      "position": [
        600,
        912
      ],
      "params": {
        "aggs": "VendorID:count, total_amount:mean",
        "by": "tpep_pickup_datetime"
      }
    },
    {
      "id": "n9",
      "type": "chart",
      "label": "Trips per hour",
      "position": [
        1040,
        672
      ],
      "params": {
        "mark": "line",
        "series": "",
        "x": "tpep_pickup_datetime",
        "y": "VendorID count"
      }
    },
    {
      "id": "n10",
      "type": "chart",
      "label": "Distance histogram",
      "position": [
        600,
        496
      ],
      "params": {
        "bins": 20,
        "mark": "histogram",
        "series": "",
        "x": "",
        "y": "trip_distance"
      }
    },
    {
      "id": "n11",
      "type": "value_counts",
      "label": "Payment counts",
      "position": [
        300,
        368
      ],
      "params": {
        "column": "payment_type"
      }
    },
    {
      "id": "n12",
      "type": "describe",
      "label": "Describe",
      "position": [
        300,
        592
      ],
      "params": {}
    },
    {
      "id": "n13",
      "type": "filter",
      "label": "Keep columns",
      "position": [
        300,
        480
      ],
      "params": {
        "columns": "total_amount, trip_distance, passenger_count"
      }
    },
    {
      "id": "n14",
      "type": "change_headers",
      "label": "Rename",
      "position": [
        600,
        384
      ],
      "params": {
        "mapping": [
          {
            "from": "total_amount",
            "to": "total"
          },
          {
            "from": "trip_distance",
            "to": "miles"
          }
        ]
      }
    },
    {
      "id": "n15",
      "type": "astype",
      "label": "Passengers int",
      "position": [
        1040,
        432
      ],
      "params": {
        "column": "passenger_count",
        "dtype": "int"
      }
    },
    {
      "id": "n16",
      "type": "to_csv",
      "label": "Write slim",
      "position": [
        1480,
        576
      ],
      "params": {
        "index": "no",
        "path": "../.data/nyc/out/slim.csv",
        "sep": ","
      }
    },
    {
      "id": "n17",
      "type": "read_parquet",
      "label": "taxi_1m.parquet",
      "position": [
        0,
        704
      ],
      "params": {
        "path": "../.data/nyc/taxi_1m.parquet"
      }
    },
    {
      "id": "n18",
      "type": "groupby",
      "label": "Parquet by vendor",
      "position": [
        300,
        928
      ],
      "params": {
        "aggs": "total_amount:sum",
        "by": "VendorID"
      }
    }
  ],
  "edges": [
    {
      "id": "n1:out->n2:in",
      "from": "n1",
      "from_port": "out",
      "to": "n2",
      "to_port": "in"
    },
    {
      "id": "n2:out->n3:in",
      "from": "n2",
      "from_port": "out",
      "to": "n3",
      "to_port": "in"
    },
    {
      "id": "n3:out->n4:in",
      "from": "n3",
      "from_port": "out",
      "to": "n4",
      "to_port": "in"
    },
    {
      "id": "n4:out->n5:in",
      "from": "n4",
      "from_port": "out",
      "to": "n5",
      "to_port": "in"
    },
    {
      "id": "n5:out->n6:in",
      "from": "n5",
      "from_port": "out",
      "to": "n6",
      "to_port": "in"
    },
    {
      "id": "n1:out->n7:in",
      "from": "n1",
      "from_port": "out",
      "to": "n7",
      "to_port": "in"
    },
    {
      "id": "n7:out->n8:in",
      "from": "n7",
      "from_port": "out",
      "to": "n8",
      "to_port": "in"
    },
    {
      "id": "n8:out->n9:in",
      "from": "n8",
      "from_port": "out",
      "to": "n9",
      "to_port": "in"
    },
    {
      "id": "n2:out->n10:in",
      "from": "n2",
      "from_port": "out",
      "to": "n10",
      "to_port": "in"
    },
    {
      "id": "n1:out->n11:in",
      "from": "n1",
      "from_port": "out",
      "to": "n11",
      "to_port": "in"
    },
    {
      "id": "n1:out->n12:in",
      "from": "n1",
      "from_port": "out",
      "to": "n12",
      "to_port": "in"
    },
    {
      "id": "n1:out->n13:in",
      "from": "n1",
      "from_port": "out",
      "to": "n13",
      "to_port": "in"
    },
    {
      "id": "n13:out->n14:in",
      "from": "n13",
      "from_port": "out",
      "to": "n14",
      "to_port": "in"
    },
    {
      "id": "n14:out->n15:in",
      "from": "n14",
      "from_port": "out",
      "to": "n15",
      "to_port": "in"
    },
    {
      "id": "n15:out->n16:in",
      "from": "n15",
      "from_port": "out",
      "to": "n16",
      "to_port": "in"
    },
    {
      "id": "n17:out->n18:in",
      "from": "n17",
      "from_port": "out",
      "to": "n18",
      "to_port": "in"
    }
  ],
  "marks": [],
  "view": {
    "dock": {
      "left": 224.60045,
      "right": 398.3383,
      "bottom": 228.44464
    },
    "minimap": false
  },
  "camera": {
    "x": 72.0,
    "y": 69.905594,
    "zoom": 0.27009347
  }
}
