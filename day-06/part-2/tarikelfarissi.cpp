#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <queue>


using namespace std;


string Run(const string& input) {
  array<array<uint16_t, 4>, 2048> neighbors {};
  array<uint16_t, 2048> seenNumbers {};
  uint16_t readNumber = 0;
  uint16_t originNumber = 0;
  uint16_t originNumberIdx = 0;
  for (auto ch = input.begin(); ch <= input.end(); ch++) {
    switch (*ch) {
      case '-': {
        originNumber = readNumber;
        readNumber = 0;
        originNumberIdx = -1;
        while (neighbors[originNumber][++originNumberIdx]) {}
        break;
      }
      case ',' :
      case '\n' :
      case 0 : {
        neighbors[originNumber][originNumberIdx++] = readNumber;
        int8_t idx = -1;
        while (neighbors[readNumber][++idx]) {}
        neighbors[readNumber][idx] = originNumber;
        readNumber = 0;
        break;
      }
      default: {
        readNumber = readNumber*10 + (*ch-'0');
      }
    }
  }
  vector<uint16_t> corners;
  for (int i = 0; i < 2048; i ++) {
    if (neighbors[i][0] && !neighbors[i][2]) {
      corners.push_back(i);
    }
  }
  
  queue<uint16_t> toVisit;
  toVisit.push(corners[0]);
  uint16_t size_batch = 1;
  uint16_t distance = 1;
  uint16_t neighborCorner = 0;
  uint16_t d_a1 = 0;
  uint16_t d_a2 = 0;
  uint16_t d_a3 = 0;
  uint16_t d_a2026 = 0;
  uint16_t d_ab = 0;
  uint16_t searchedValues = 5;
  while (searchedValues) {
    uint16_t val = toVisit.front();
    toVisit.pop();
    for (uint16_t neighbor = 0; neighbor < 4; neighbor ++) {
      if (seenNumbers[neighbors[val][neighbor]]) continue;
      for (uint8_t i = 1; i < 4; i ++) {
        if (!neighborCorner && neighbors[val][neighbor] == corners[i]) {
          neighborCorner = corners[i];
          d_ab = distance;
          searchedValues --;
        }
      }
      if (!d_a1 && neighbors[val][neighbor] == 1) {
        d_a1 = distance;
        searchedValues --;
      }
      if (!d_a2 && neighbors[val][neighbor] == 2) {
        d_a2 = distance;
        searchedValues --;
      }
      if (!d_a3 && neighbors[val][neighbor] == 3) {
        d_a3 = distance;
        searchedValues --;
      }
      if (!d_a2026 && neighbors[val][neighbor] == 2026) {
        d_a2026 = distance;
        searchedValues --;
      }
      seenNumbers[neighbors[val][neighbor]] = 1;
      toVisit.push(neighbors[val][neighbor]);
    }
    if (!(--size_batch)) {
      size_batch = toVisit.size();
      distance ++;
    }
  }
  seenNumbers.fill(0);
  while (!toVisit.empty()) {
    toVisit.pop();
  }
  toVisit.push(neighborCorner);
  uint16_t d_b1 = 0;
  uint16_t d_b2 = 0;
  uint16_t d_b3 = 0;
  uint16_t d_b2026 = 0;
  searchedValues = 4;
  size_batch = 1;
  distance = 1;
  while (searchedValues) {
    uint16_t val = toVisit.front();
    toVisit.pop();
    for (uint16_t neighbor = 0; neighbor < 4; neighbor ++) {
      if (seenNumbers[neighbors[val][neighbor]]) continue;
      if (!d_b1 && neighbors[val][neighbor] == 1) {
        d_b1 = distance;
        searchedValues --;
      }
      if (!d_b2 && neighbors[val][neighbor] == 2) {
        d_b2 = distance;
        searchedValues --;
      }
      if (!d_b3 && neighbors[val][neighbor] == 3) {
        d_b3 = distance;
        searchedValues --;
      }
      if (!d_b2026 && neighbors[val][neighbor] == 2026) {
        d_b2026 = distance;
        searchedValues --;
      }
      seenNumbers[neighbors[val][neighbor]] = 1;
      toVisit.push(neighbors[val][neighbor]);
    }
    if (!(--size_batch)) {
      size_batch = toVisit.size();
      distance ++;
    }
  }
  uint16_t ya1 = (d_a1 + d_b1 - d_ab) / 2;
  uint16_t xa1 = (d_a1 - ya1);
  uint16_t ya2 = (d_a2 + d_b2 - d_ab) / 2;
  uint16_t xa2 = (d_a2 - ya2);
  uint16_t ya3 = (d_a3 + d_b3 - d_ab) / 2;
  uint16_t xa3 = (d_a3 - ya3);
  uint16_t ya2026 = (d_a2026 + d_b2026 - d_ab) / 2;
  uint16_t xa2026 = (d_a2026 - ya2026);

  uint16_t x1 = 47;
  uint16_t x2 = 29;
  uint16_t x3 = 56;
  uint16_t y1 = 30;
  uint16_t y2 = 59;
  uint16_t y3 = 35;

  array<array<int, 2>, 8> candidates_a1 {{
    {x1 + ya1, y1 + xa1},
    {x1 + ya1, y1 - xa1},
    {x1 - ya1, y1 + xa1},
    {x1 - ya1, y1 - xa1},
    {x1 + xa1, y1 + ya1},
    {x1 + xa1, y1 - ya1},
    {x1 - xa1, y1 + ya1},
    {x1 - xa1, y1 - ya1},
  }};

  array<array<int, 2>, 8> candidates_a2 {{
    {x2 + ya2, y2 + xa2},
    {x2 + ya2, y2 - xa2},
    {x2 - ya2, y2 + xa2},
    {x2 - ya2, y2 - xa2},
    {x2 + xa2, y2 + ya2},
    {x2 + xa2, y2 - ya2},
    {x2 - xa2, y2 + ya2},
    {x2 - xa2, y2 - ya2},
  }};

  array<array<int, 2>, 8> candidates_a3 {{
    {x3 + ya3, y3 + xa3},
    {x3 + ya3, y3 - xa3},
    {x3 - ya3, y3 + xa3},
    {x3 - ya3, y3 - xa3},
    {x3 + xa3, y3 + ya3},
    {x3 + xa3, y3 - ya3},
    {x3 - xa3, y3 + ya3},
    {x3 - xa3, y3 - ya3},
  }};

  int x_a = 0;
  int y_a = 0;
  bool r_a = true;
  for (size_t first_candidate = 0; first_candidate < candidates_a1.size(); first_candidate ++) {
    for (array<int, 2>& candidate_2 : candidates_a2) {
      for (array<int, 2>& candidate_3 : candidates_a3) {
        if (candidates_a1[first_candidate][0] == candidate_2[0]
          && candidates_a1[first_candidate][1] == candidate_2[1]
          && candidate_2[0] == candidate_3[0]
          && candidate_2[1] == candidate_3[1]) {
          x_a = candidate_2[0];
          y_a = candidate_2[1];
          if (first_candidate > 3) r_a = false;
          break;
        }
      }
    }
  }

  int x_2026 = r_a ? ya2026 : xa2026;
  if (x_a > x1 || x_a > x2 || x_a > x3) {
    x_2026 = x_a - x_2026;
  }
  else {
    x_2026 = x_a + x_2026;
  }
  int y_2026 = r_a ? xa2026 : ya2026;
  if (y_a > y1 || y_a > y2 || y_a > y3) {
    y_2026 = y_a - y_2026;
  }
  else {
    y_2026 = y_a + y_2026;
  }


  return (to_string(x_2026) + ',' + to_string(y_2026));
}

int main(int argc, char* argv[]) {
  if (argc < 2) {
    cout << "Missing one argument" << endl;
    exit(1);
  }
  auto args = span(argv, static_cast<size_t>(argc));

  auto start = chrono::high_resolution_clock::now();
  auto answer = Run(args[1]);
  auto end = chrono::high_resolution_clock::now();

  cout << "_duration:"
            << chrono::duration<float, milli>(end - start).count()
            << "\n";

  cout << answer << "\n";
  return 0;
}
