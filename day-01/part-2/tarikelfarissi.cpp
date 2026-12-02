#include <algorithm>
#include <array>
#include <chrono>
#include <climits>
#include <iostream>
#include <span>
#include <sstream>
#include <string>


int threeSmallerOccurences(const std::array<int, 1000>& seen_ids) {
  auto cmp = [&](const int& a, const int& b) {
    return (a < 0 ? INT_MAX : seen_ids[a]) > (b < 0 ? INT_MAX : seen_ids[b]);
  };
  std::array<int, 3> least_seen_ids {-1, -1, -1};
  for (int i = 0; i < 1000; i ++) {
    if (seen_ids[i] == 0 || (least_seen_ids[0] >= 0 && seen_ids[i] > seen_ids[least_seen_ids[0]])) {
      continue;
    }
    least_seen_ids[0] = i;
    std::sort(least_seen_ids.begin(), least_seen_ids.end(), cmp);
  }
  return least_seen_ids[0] * least_seen_ids[1] * least_seen_ids[2];
}

std::string Run(const std::string& input) {
  size_t start = 0;
  size_t end = input.find("\n", start);
  std::string line;
  std::array<int, 1000> seen_ids {};
  while (end != std::string::npos) {
    line = input.substr(start, end - start);
    seen_ids[std::stoi(line)]++;
    start = end + 1;
    end = input.find("\n", start);
  }
  return std::to_string(threeSmallerOccurences(seen_ids));
}

int main(int argc, char* argv[]) {
  if (argc < 2) {
    std::cout << "Missing one argument" << std::endl;
    exit(1);
  }
  auto args = std::span(argv, static_cast<size_t>(argc));

  auto start = std::chrono::high_resolution_clock::now();
  auto answer = Run(args[1]);
  auto end = std::chrono::high_resolution_clock::now();

  std::cout << "_duration:"
            << std::chrono::duration<float, std::milli>(end - start).count()
            << "\n";

  std::cout << answer << "\n";
  return 0;
}
