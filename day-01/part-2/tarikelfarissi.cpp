#include <algorithm>
#include <array>
#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>


std::string Run(const std::string& input) {
  std::array<int16_t, 901> seen_ids {};
  seen_ids[900] = INT16_MAX;
  for (uint16_t i = 0; i < (uint16_t)input.size(); i += static_cast<uint16_t>(4)) {
    seen_ids[(input[i]-'1') * 100 + (input[i + 1]-'0')*10 + (input[i + 2]-'0')] ++;
  }
  std::array<uint16_t, 3> least_seen_ids {900, 900, 900};
  for (uint16_t i = 0; i < 900; i ++) {
    if (seen_ids[i] > static_cast<uint16_t>(0) && seen_ids[i] < seen_ids[least_seen_ids[0]]) {
      least_seen_ids[0] = i;
      if (seen_ids[least_seen_ids[0]] < seen_ids[least_seen_ids[1]])
        std::swap(least_seen_ids[0], least_seen_ids[1]);
      if (seen_ids[least_seen_ids[1]] < seen_ids[least_seen_ids[2]])
        std::swap(least_seen_ids[1], least_seen_ids[2]);
      }    
  }
  return std::to_string((least_seen_ids[0]+100) * (least_seen_ids[1]+100) * (least_seen_ids[2]+100));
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
